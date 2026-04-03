//! CLI argument definitions and main entry point.

use clap::Parser;
use oh_api::AnthropicApiClient;
use oh_config::{load_settings, CliOverrides};
use oh_engine::QueryEngine;
use oh_hooks::executor::{HookExecutionContext, HookExecutor};
use oh_hooks::loader::HookRegistry;
use oh_hooks::{HookEvent, HookExecutorTrait};
use oh_permissions::PermissionChecker;
use oh_tools::create_default_tool_registry;
use std::path::PathBuf;
use std::sync::Arc;

/// OpenHarness — an AI-powered coding assistant
#[derive(Parser, Debug)]
#[command(name = "openharness", version, about)]
pub struct Args {
    /// Continue the most recent session
    #[arg(short = 'c', long = "continue")]
    pub continue_session: bool,

    /// Resume a specific session by ID or name
    #[arg(short = 'r', long)]
    pub resume: Option<String>,

    /// Session name
    #[arg(short = 'n', long)]
    pub name: Option<String>,

    /// Model to use
    #[arg(short = 'm', long)]
    pub model: Option<String>,

    /// Effort level
    #[arg(long)]
    pub effort: Option<String>,

    /// Maximum turns
    #[arg(long)]
    pub max_turns: Option<u32>,

    /// Print mode: provide a prompt and exit
    #[arg(short = 'p', long = "print")]
    pub prompt: Option<String>,

    /// Output format (text or json)
    #[arg(long, default_value = "text")]
    pub output_format: String,

    /// Permission mode (default, plan, full_auto)
    #[arg(long)]
    pub permission_mode: Option<String>,

    /// Skip all permission checks (dangerous!)
    #[arg(long)]
    pub dangerously_skip_permissions: bool,

    /// Override system prompt
    #[arg(short = 's', long)]
    pub system_prompt: Option<String>,

    /// Append to system prompt
    #[arg(long)]
    pub append_system_prompt: Option<String>,

    /// Path to settings file
    #[arg(long)]
    pub settings: Option<String>,

    /// Enable debug logging
    #[arg(short = 'd', long)]
    pub debug: bool,

    /// MCP config file path
    #[arg(long)]
    pub mcp_config: Option<String>,

    /// Bare mode (no CLAUDE.md, no memory)
    #[arg(long)]
    pub bare: bool,
}

/// Main CLI entry point.
pub async fn run(args: Args) -> Result<(), Box<dyn std::error::Error>> {
    // Load settings
    let config_path = args.settings.as_deref().map(PathBuf::from);
    let settings = load_settings(config_path.as_ref().map(|p| p.as_path()))?;

    // Apply CLI overrides
    let settings = settings.merge_cli_overrides(CliOverrides {
        model: args.model,
        max_tokens: None,
        base_url: None,
        system_prompt: args.system_prompt.clone(),
        api_key: None,
    });

    // Resolve API key
    let api_key = settings.resolve_api_key()?;

    // Create API client
    let api_client = Arc::new(AnthropicApiClient::new(
        &api_key,
        settings.base_url.as_deref(),
    ));

    // Create tool registry
    let tool_registry = Arc::new(create_default_tool_registry());

    // Create permission checker — apply CLI override for permission mode
    let mut perm_settings = settings.permission.clone();
    if args.dangerously_skip_permissions {
        perm_settings.mode = oh_types::permissions::PermissionMode::FullAuto;
    } else if let Some(ref mode) = args.permission_mode {
        match mode.as_str() {
            "full_auto" | "auto" => perm_settings.mode = oh_types::permissions::PermissionMode::FullAuto,
            "plan" => perm_settings.mode = oh_types::permissions::PermissionMode::Plan,
            _ => {} // keep default
        }
    }
    let permission_checker = Arc::new(PermissionChecker::new(perm_settings));

    // Create hook registry and executor
    let mut hook_registry = HookRegistry::new();
    hook_registry.merge_from_map(&settings.hooks);

    // Load plugins
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let plugins = oh_plugins::load_all_plugins(&cwd, &settings.enabled_plugins);
    for plugin in &plugins {
        if plugin.enabled {
            hook_registry.merge_from_map(&plugin.hooks);
            tracing::info!(plugin = %plugin.name(), "Loaded plugin");
        }
    }

    let hook_executor = Arc::new(HookExecutor::new(
        hook_registry,
        HookExecutionContext {
            cwd: cwd.clone(),
            api_client: api_client.clone(),
            default_model: settings.model.clone(),
        },
    ));

    // Build system prompt
    let system_prompt = args
        .system_prompt
        .unwrap_or_else(|| "You are a helpful AI coding assistant.".into());

    // Create engine
    let mut engine = QueryEngine::new(
        api_client,
        tool_registry,
        permission_checker,
        cwd,
        settings.model.clone(),
        system_prompt,
        settings.max_tokens,
    );
    engine.set_hook_executor(hook_executor.clone());

    if let Some(max_turns) = args.max_turns {
        engine.set_max_turns(max_turns);
    }

    // Fire SessionStart hook
    hook_executor
        .execute(
            HookEvent::SessionStart,
            serde_json::json!({"model": settings.model}),
        )
        .await;

    // Print mode: submit prompt and exit
    if let Some(prompt) = args.prompt {
        let events = engine.submit_message(&prompt).await?;
        let mut printed_text = false;
        for (event, _) in &events {
            match event {
                oh_types::stream_events::StreamEvent::AssistantTextDelta(delta) => {
                    print!("{}", delta.text);
                    printed_text = true;
                }
                oh_types::stream_events::StreamEvent::AssistantTurnComplete(turn) => {
                    if !printed_text {
                        // API client returned complete message without streaming deltas
                        print!("{}", turn.message.text());
                    }
                    println!();
                }
                _ => {}
            }
        }
        // Fire SessionEnd hook before exiting print mode
        hook_executor
            .execute(
                HookEvent::SessionEnd,
                serde_json::json!({"reason": "print_mode_complete"}),
            )
            .await;
        return Ok(());
    }

    // Interactive TUI mode
    let perm_mode_display = format!("{}", settings.permission.mode);
    crate::ui::app::run_tui(engine, hook_executor, settings.model.clone(), perm_mode_display).await?;

    Ok(())
}

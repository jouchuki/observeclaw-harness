//! Load skills by name tool.

use async_trait::async_trait;
use oh_types::tools::{ToolExecutionContext, ToolResult};

pub struct SkillTool;

#[async_trait]
impl crate::traits::Tool for SkillTool {
    fn name(&self) -> &str {
        "Skill"
    }

    fn description(&self) -> &str {
        "Read a bundled, user, or plugin skill by name."
    }

    fn input_schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "skill": {
                    "type": "string",
                    "description": "The skill name to look up"
                },
                "args": {
                    "type": "string",
                    "description": "Optional arguments for the skill"
                }
            },
            "required": ["skill"]
        })
    }

    fn is_read_only(&self, _arguments: &serde_json::Value) -> bool {
        true
    }

    async fn execute(
        &self,
        arguments: serde_json::Value,
        context: &ToolExecutionContext,
    ) -> ToolResult {
        let skill_name = match arguments.get("skill").and_then(|v| v.as_str()) {
            Some(s) => s,
            None => return ToolResult::error("Missing required parameter: skill"),
        };

        // Look up the skill in context metadata where a skill_registry would be
        // stored as a JSON object mapping skill names to their content.
        if let Some(registry) = context.metadata.get("skill_registry") {
            if let Some(obj) = registry.as_object() {
                // Try exact match, then lowercase.
                let content = obj
                    .get(skill_name)
                    .or_else(|| obj.get(&skill_name.to_lowercase()));

                if let Some(val) = content {
                    if let Some(text) = val.as_str() {
                        return ToolResult::success(text);
                    }
                    // If the value is a JSON object with a "content" field, use that.
                    if let Some(text) = val.get("content").and_then(|v| v.as_str()) {
                        return ToolResult::success(text);
                    }
                }
            }
        }

        ToolResult::error(format!("Skill not found: {skill_name}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::traits::Tool;
    use oh_types::tools::ToolExecutionContext;

    fn ctx() -> ToolExecutionContext {
        ToolExecutionContext::new(std::env::current_dir().unwrap())
    }

    #[test]
    fn test_schema_has_required_skill() {
        let tool = SkillTool;
        let schema = tool.input_schema();
        let required = schema["required"].as_array().unwrap();
        assert!(required.iter().any(|v| v == "skill"));
    }

    #[test]
    fn test_schema_has_optional_args() {
        let tool = SkillTool;
        let schema = tool.input_schema();
        let props = schema["properties"].as_object().unwrap();
        assert!(props.contains_key("args"));
    }

    #[test]
    fn test_is_read_only_returns_true() {
        let tool = SkillTool;
        assert!(tool.is_read_only(&serde_json::json!({})));
    }

    #[tokio::test]
    async fn test_skill_not_found() {
        let tool = SkillTool;
        let result = tool
            .execute(serde_json::json!({"skill": "nonexistent"}), &ctx())
            .await;
        assert!(result.is_error);
        assert_eq!(result.output, "Skill not found: nonexistent");
    }

    #[tokio::test]
    async fn test_missing_skill_param() {
        let tool = SkillTool;
        let result = tool.execute(serde_json::json!({}), &ctx()).await;
        assert!(result.is_error);
        assert!(result.output.contains("skill"));
    }

    #[tokio::test]
    async fn test_skill_found_in_registry() {
        let tool = SkillTool;
        let mut context = ctx();
        context.metadata.insert(
            "skill_registry".to_string(),
            serde_json::json!({
                "commit": "Instructions for committing code..."
            }),
        );
        let result = tool
            .execute(serde_json::json!({"skill": "commit"}), &context)
            .await;
        assert!(!result.is_error);
        assert_eq!(result.output, "Instructions for committing code...");
    }

    #[tokio::test]
    async fn test_skill_found_case_insensitive() {
        let tool = SkillTool;
        let mut context = ctx();
        context.metadata.insert(
            "skill_registry".to_string(),
            serde_json::json!({
                "commit": "Commit instructions"
            }),
        );
        let result = tool
            .execute(serde_json::json!({"skill": "Commit"}), &context)
            .await;
        assert!(!result.is_error);
        assert_eq!(result.output, "Commit instructions");
    }

    #[tokio::test]
    async fn test_skill_with_content_field() {
        let tool = SkillTool;
        let mut context = ctx();
        context.metadata.insert(
            "skill_registry".to_string(),
            serde_json::json!({
                "review": {"content": "Review skill content"}
            }),
        );
        let result = tool
            .execute(serde_json::json!({"skill": "review"}), &context)
            .await;
        assert!(!result.is_error);
        assert_eq!(result.output, "Review skill content");
    }
}

//! A tool's arguments. Like rmcp's own `Parameters`, except that errors name the field.

use std::borrow::Cow;

use rmcp::ErrorData;
use rmcp::handler::server::common::FromContextPart;
use rmcp::handler::server::tool::ToolCallContext;
use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde::de::DeserializeOwned;
use serde_json::Value;
use voxed_core::document::Pose;
use voxed_core::input;
use voxed_core::session::PartFile;

/// The `tool` macro finds the arguments, and so their schema, by this type's name.
pub struct Parameters<P>(pub P);

impl<S, P: DeserializeOwned> FromContextPart<ToolCallContext<'_, S>> for Parameters<P> {
    fn from_context_part(context: &mut ToolCallContext<S>) -> Result<Self, ErrorData> {
        let arguments = context.arguments.take().unwrap_or_default();
        input::read(Value::Object(arguments))
            .map(Self)
            // With exactly this beginning, rmcp hands the message to the agent as the tool's
            // answer rather than failing the request.
            .map_err(|error| {
                let message = format!("failed to deserialize parameters: {}", error.message);
                ErrorData::invalid_params(message, None)
            })
    }
}

impl<P: JsonSchema> JsonSchema for Parameters<P> {
    fn schema_name() -> Cow<'static, str> {
        P::schema_name()
    }

    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        P::json_schema(generator)
    }
}

/// How a pose is described to agents. It is read by `voxed_core`, whose errors say more than
/// those of a choice between two types.
#[derive(JsonSchema)]
#[serde(untagged)]
#[schemars(inline)]
#[expect(dead_code, reason = "only its schema is used")]
pub enum PoseArgument {
    Name(String),
    WrittenOut(Pose),
}

/// How a part to show in a picture is described. Read by `voxed_core` too.
#[derive(JsonSchema)]
#[serde(untagged)]
#[schemars(inline)]
#[expect(dead_code, reason = "only its schema is used")]
pub enum WithArgument {
    File(String),
    Part(PartFile),
    Without(()),
}

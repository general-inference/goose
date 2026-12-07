# oi-kit-developer

Goose's developer tools for oi-kit agents: `read`, `write`, `edit`, `shell`, `tree` and
`read_image`. Tool schemas, the instructions in `prompts/` and behavior tests live here.

Register `Developer` with `oi_kit_agent::tool::ToolOperation::with_provider`, or call
`Developer::call_tool` from a provider of your own. The host session implements
`DeveloperSession` to supply the working directory, session identifier and default timeout.
The oi-kit emitter carries shell output notifications and cancellation. Keep the provider
alive so saved shell output remains available between calls.

Filesystem and process access use the host account unless a backend is supplied
(`filesystem::FileSystem`, `process`, `image::ImageHttp`).

From the repository root: `cargo test -p oi-kit-developer` and
`cargo clippy -p oi-kit-developer --all-targets -- -D warnings`.

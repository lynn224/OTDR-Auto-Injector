# AI provider integration plan

AI is optional and must not be on the critical path. Planned adapters: Gemini, OpenAI, and Ollama-compatible local endpoint. BYOK keys are stored in Android Keystore / Windows Credential Manager; never in profiles or logs. Rust validates all AI proposals against evidence IDs and deterministic constraints. AI may investigate ambiguous mappings but cannot fabricate measurement values or inject directly. This is a design plan, not implemented provider code.

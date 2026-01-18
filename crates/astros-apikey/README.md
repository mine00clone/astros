# astros-apikey

Astros API Key management client for generating, listing, and removing API keys using Sui wallet signatures.

## Examples

This crate includes examples for capturing raw API responses before implementing parsing logic. This follows the project's guideline to **always inspect actual API responses** before writing code.

### Capture Server Time Response

```bash
cargo run --example capture_server_time
```

This will:
1. Call `GET /api/third/info/time`
2. Display the raw response
3. Save it to `tests/raw_responses/server_time_YYYYMMDD_HHMMSS.json`

### Capture API Key List Response

```bash
cargo run --example capture_list_response
```

This will:
1. Sign a "List API Keys" message with your Sui wallet
2. Call `POST /api/contract-sub-provider/user/apikey/list`
3. Display the raw response
4. Save it to `tests/raw_responses/list_YYYYMMDD_HHMMSS.json`

### Capture API Key Apply Response

```bash
cargo run --example capture_apply_response
```

This will:
1. Sign a "Create API Key" message with your Sui wallet
2. Call `POST /api/contract-sub-provider/user/apikey/apply`
3. Display the raw response including status, headers, and body
4. Save it to `tests/raw_responses/apply_YYYYMMDD_HHMMSS.json`

**Note**: This will create a test API key labeled "test-capture-response". You may want to delete it afterwards.

## Environment Setup

Create a `.env` file in the project root:

```bash
SUI_PRIVATE_KEY=suiprivkey1...
ASTROS_BASE_URL=https://api.astros.ag
```

## Workflow

Following the project's API implementation guidelines:

1. **Run the example** to capture the raw response
2. **Inspect the saved JSON file** to understand the actual data structure
3. **Only after confirming the real response**, implement parsing logic
4. **Never guess** the API structure based on documentation alone

## Saved Response Format

All captured responses are saved in this format:

```json
{
  "endpoint": "https://api.astros.ag/api/...",
  "timestamp": "20250119_123456",
  "request": { /* request body if applicable */ },
  "response": {
    "status": 200,
    "headers": [ /* response headers */ ],
    "body": "{ /* raw response body */ }"
  }
}
```

## Troubleshooting

If you get an error like "expected value at line 1 column 1", the examples will show you:

- The actual HTTP status code
- The actual response headers
- The actual response body (might be empty, HTML error page, etc.)

This helps you understand what went wrong instead of guessing.

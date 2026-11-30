# Run from the repository root with Finch, curl, and jq on PATH.
Output docs/src/content/user-guide/assets/mcp.gif

Set Shell "bash"
Set Theme "Dracula"
Set FontSize 22
Set Width 1200
Set Height 510
Set TypingSpeed 32ms
Set Framerate 15

Hide
Type `demo_dir=$(mktemp -d); cd "$demo_dir"; export PS1='$ '; mcp() { curl -fsS --max-time 5 -H 'Content-Type: application/json' -H 'Accept: application/json, text/event-stream' -H 'MCP-Protocol-Version: 2025-11-25' --data "$1" "$(jq -r 'select(.event == "mcp_listening") | .url' mcp.log)"; }; clear`
Enter
Sleep 750ms
Show
Type "finch start mcp --port 0 2>mcp.log &"
Enter
Sleep 1s
Type `jq -r 'select(.event == "mcp_listening") | .url' mcp.log`
Enter
Sleep 1600ms
Hide
Type `trap 'kill "$server_pid" 2>/dev/null; rm -rf -- "$demo_dir"' EXIT; server_pid=$!; init='{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"finch-demo","version":"1.0"}}}'; ready='{"jsonrpc":"2.0","method":"notifications/initialized"}'; list='{"jsonrpc":"2.0","id":2,"method":"tools/list"}'; clear`
Enter
Sleep 500ms
Show
Type `mcp "$init" | jq '.result | {serverInfo, protocolVersion}'`
Enter
Sleep 2300ms
Type `mcp "$ready"`
Enter
Sleep 600ms
Type `mcp "$list" | jq -r '.result.tools[].name'`
Enter
Sleep 4500ms
Hide
Type `kill "$server_pid"; wait "$server_pid" 2>/dev/null; rm -rf -- "$demo_dir"; trap - EXIT`
Enter
Sleep 500ms

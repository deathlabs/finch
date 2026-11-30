# Run from the repository root with Finch on PATH.
# The SSP and the entries in this demo are fictional.
Output docs/src/content/user-guide/assets/tui.gif

Set Shell "bash"
Set Theme "Dracula"
Set FontSize 22
Set Width 1200
Set Height 650
Set TypingSpeed 28ms
Set Framerate 15

Hide
Type `demo_dir=$(mktemp -d); trap 'rm -rf -- "$demo_dir"' EXIT; cp docs/src/demos/tui/tui-ssp.json "$demo_dir/ssp.json"; cd "$demo_dir"; export PS1='$ '; clear`
Enter
Sleep 750ms
Show
Type "finch start tui --ssp ssp.json"
Enter
Sleep 2s
Enter
Sleep 800ms
Enter
Sleep 800ms
Enter
Sleep 800ms
Enter
Sleep 1200ms
Space
Sleep 650ms
Enter
Sleep 1100ms
Enter
Sleep 1300ms
Space
Sleep 650ms
Enter
Sleep 1200ms
Enter
Sleep 900ms
Type "The gateway filters HTTP requests before forwarding them."
Enter
Sleep 1100ms
Type "2030-12-31"
Enter
Sleep 1400ms
Type "n"
Enter
Sleep 1100ms
Enter
Sleep 3600ms
Hide
Ctrl+C
Sleep 600ms
Type `cd /; rm -rf -- "$demo_dir"; trap - EXIT`
Enter
Sleep 500ms

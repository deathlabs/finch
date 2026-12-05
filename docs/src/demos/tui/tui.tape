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
Sleep 3s
Enter
Sleep 3s
Enter
Sleep 2s
Enter
Sleep 2s
Enter
Sleep 2s
Enter
Sleep 3s
Space
Sleep 2s
Enter
Sleep 2s
Enter
Sleep 3s
Type "10020"
Sleep 1500ms
Enter
Sleep 2500ms
Enter
Sleep 2500ms
Type "The gateway filters HTTP requests before forwarding them."
Sleep 1500ms
Enter
Sleep 2500ms
Type "2030-12-31"
Sleep 1500ms
Enter
Sleep 2500ms
Type "n"
Sleep 750ms
Enter
Sleep 3s
Enter
Sleep 5s
Hide
Ctrl+C
Sleep 600ms
Type `cd /; rm -rf -- "$demo_dir"; trap - EXIT`
Enter
Sleep 500ms

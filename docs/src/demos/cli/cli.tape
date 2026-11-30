# Run from the repository root with Finch on PATH.
Output docs/src/content/user-guide/assets/cli.gif

Set Shell "bash"
Set Theme "Dracula"
Set FontSize 22
Set Width 1200
Set Height 580
Set TypingSpeed 28ms
Set Framerate 15

Hide
Type `demo_dir=$(mktemp -d); trap 'rm -rf -- "$demo_dir"' EXIT; cd "$demo_dir"; export PS1='$ '; clear`
Enter
Sleep 750ms
Show
Type `printf 'components: []\n' > mappings.yaml`
Enter
Sleep 1s
Type `finch add component --component-name WAF --type service \`
Enter
Type "  --description 'Web App Firewall' --purpose 'Filter HTTP requests'"
Enter
Sleep 1400ms
Type "finch add control --component-name WAF --control sc-7"
Enter
Sleep 1400ms
Type "finch get component --component-name WAF --output-format yaml"
Enter
Sleep 3800ms
Hide
Type `cd /; rm -rf -- "$demo_dir"; trap - EXIT`
Enter
Sleep 500ms

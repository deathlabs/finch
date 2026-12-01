# Run from the repository root with Grype and the Finch generator from ab7c681 on PATH.
# The fixtures are fictional. The local Grype database must contain GHSA-jfh8-c2jp-5v3q.
Output docs/src/content/user-guide/assets/generate.gif

Set Shell "bash"
Set Theme "Dracula"
Set FontSize 22
Set Width 1200
Set Height 580
Set TypingSpeed 28ms
Set Framerate 15

Hide
Type@1ms `demo_dir=$(mktemp -d); trap 'rm -rf -- "$demo_dir"' EXIT; cp docs/src/demos/generate/go-mappings.yaml "$demo_dir/mappings.yaml"; cp docs/src/demos/generate/log4j.cdx.json "$demo_dir/log4j-sbom.json"; cd "$demo_dir"; export PS1='$ '; clear`
Enter
Type@1ms `export GRYPE_CHECK_FOR_APP_UPDATE=false GRYPE_DB_AUTO_UPDATE=false GRYPE_DB_VALIDATE_AGE=false GRYPE_DB_VALIDATE_BY_HASH_ON_START=false; SCAN_TARGET=sbom:log4j-sbom.json`
Enter
Type@1ms `show_demo_finding() { awk '/^NAME/ { printf "%-12s %-21s %-10s %s%s", "NAME", "VULNERABILITY", "SEVERITY", "STATUS", ORS } $5 == "GHSA-jfh8-c2jp-5v3q" { printf "%-12s %-21s %-10s %s%s", $1, $5, $6, ($0 ~ /suppressed/ ? "suppressed" : "reported"), ORS }'; }; clear`
Enter
Sleep 750ms
Show
Type `grype "$SCAN_TARGET" \`
Enter
Type "  --quiet | show_demo_finding"
Enter
Wait+Line@30s /^\$\s*$/
Sleep 4s
Type `finch generate \`
Enter
Type `  --mappings mappings.yaml \`
Enter
Type `  --tool grype \`
Enter
Type "  --output-dir ."
Enter
Wait+Line@30s /^\$\s*$/
Sleep 4s
Type `grype "$SCAN_TARGET" \`
Enter
Type `  --config grype-ignore.yaml \`
Enter
Type `  --show-suppressed \`
Enter
Type "  --quiet | show_demo_finding"
Enter
Wait+Line@30s /^\$\s*$/
Sleep 4s
Hide
Type@1ms `cd /; rm -rf -- "$demo_dir"; trap - EXIT`
Enter
Sleep 500ms

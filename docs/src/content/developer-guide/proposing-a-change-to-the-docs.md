# Proposing a Change to the Docs

This guide explains how contributors can propose changes to the Finch documentation.
It assumes Finch has already been built and installed locally.

**Step 1.** Install Python 3.11 or later.

**Step 2.** Install uv.

**Step 3.** Install [VHS](https://github.com/charmbracelet/vhs).

**Step 4.** Install ttyd.

**Step 5.** Install FFmpeg.

**Step 6.** Install Chrome or Chromium.

**Step 7.** Install curl and jq.

**Step 8.** Start the Zensical preview server from the repository root.

```bash
make docs
```

Open the URL that Zensical prints in your browser.

**Step 9.** Edit the pages under `docs/src/content`. Update the navigation in `docs/src/zensical.toml` when you add, rename, or reorder a page. If you need to update or change a GIF, set `DEMO` to the name of a demo directory under `docs/src/demos` (e.g., `cli`). Then, run VHS from the repository root. VHS writes the GIFs to `docs/src/content/user-guide/assets`.

```bash
vhs "docs/src/demos/$DEMO/$DEMO.tape"
```

**Step 10.** Open a pull request. Describe what changed and how you checked it.

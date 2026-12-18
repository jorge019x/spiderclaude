# Mechanics sheet — Glass Code (rebuild of a desktop coding-agent app)

The original program's .exe is only the Electron runtime (stripped native code, no app logic);
its behaviour lives in JavaScript inside `resources/app.asar` (desktop shell, `main.cjs`) and
`resources/server.asar` (`apps/server/dist/client`, the React UI). Values below were read from
those files; nothing was pasted.

## Window (main.cjs)
| value | number | source |
|---|---|---|
| default window size | 1100 x 780 | `DEFAULT_MAIN_WINDOW_SIZE` in main.cjs |
| minimum window size | 400 x 360 | `MIN_MAIN_WINDOW_SIZE` in main.cjs |

## Sidebar (client main-C8BplcH2.js)
| value | number | source |
|---|---|---|
| default sidebar width | 256 px | `WN=256` |
| minimum sidebar width | 208 px | `KN=208` |
| maximum sidebar width | window width - 640 px (never below min) | `JN(e)=max(KN, floor(e)-640)` |
| width clamp | clamp(width, min, max) | `YN` |

## Themes (client index.html boot script)
Built-in palettes, each with light and dark: t3-chat (shown here as "Clásico"), grove ("Bosque"),
ocean ("Océano"), ember ("Brasa"), iris ("Iris"). Roles: background, foreground, accent, chrome.
Values are OKLCH and are converted to sRGB with the standard OKLab matrices.
No theme selected: light bg #ffffff / fg #262626 / accent #4f46e5; dark bg #000000 / fg #f5f5f5 / accent #818cf8.
Custom themes carry canvas/text/accent/chrome colours plus light/dark variants — the rebuild
extends this to every colour, glass, wallpaper, stickers, buttons and sections.

## Main screen (captured from the running original, 1095x781)
- Sidebar: app name + toggle, "Search", add-project and new-thread icons, "No threads yet", bottom icon row.
- Top bar: "No project / New thread" breadcrumb, panel toggles.
- Empty state: heading "What should we work on?" + project name, composer with placeholder
  "Ask anything. @ files, $ skills, / commands", attach, model label "Opus 5.5 Medium", mic,
  round send button; "Full access" below.
- Enter sends, Shift+Enter is a new line (estimated, standard composer behaviour).

## Agent
The original's local server (`server-CEv32-zf.mjs`, `runClaudeCommand`) runs
`claude -p --model <model> [--effort <effort>] --output-format json|stream-json …`; Codex goes
through `codex app-server`. The rebuild runs a configurable command line (default
`claude -p --model {model} --effort {effort} {access}`, set only when `claude` is found) with the
prompt on stdin, streams its text into the thread, and can stop it. Full access adds
`--permission-mode acceptEdits` (estimated mapping). With an empty command it answers in demo mode.

## Providers, queue and changes (round 3)
- Providers in the original's server bundle: Claude (`claude -p … --model --effort`), Codex
  (`codex app-server`; thread sources mention `codex exec`), Cursor SDK worker and OpenCode
  (139 mentions). No built-in Ollama / LM Studio client (0 mentions of "ollama"/"lmstudio"), so
  local models exist in the original only indirectly through OpenCode.
- Rebuild: Claude Code, Codex (`codex exec --skip-git-repo-check {access} -`, {access} =
  `--full-auto` or `--sandbox read-only`, estimated mapping), direct local models (new) and a
  custom command.
  - Ollama: GET /api/tags lists models; POST /api/chat with stream=true, NDJSON
    `message.content` pieces until `done`.
  - OpenAI-compatible (LM Studio default http://localhost:1234/v1): GET /models,
    POST /chat/completions with stream=true, SSE `choices[0].delta.content` until `[DONE]`.
  - Sends the system prompt + the last 30 non-error messages + the new one; temperature 0.7 default.
- Message queue: the original's Spanish strings include "Poner mensaje en cola" and
  "Cola: editar el último mensaje en cola" (client es-Cb599l1m.js). Rebuild: sending while the agent
  runs queues the message; when the run ends the next queued one is sent automatically.
- Changes panel: branch (`git rev-parse --abbrev-ref HEAD`), `git status --short`,
  `git diff HEAD` (capped at 300 KB), refreshed every 6 s in the background (estimated interval).

## Native window backdrop (decoded from the .exe)
The built-in decompiler (Ghidra pseudocode) did not finish on this 245 MB Chromium/Electron binary
(the session ended both times), and the engine's function discovery stopped at its limit, so the
call sites were found by byte pattern and decoded by hand from raw bytes:
- 0x143387170..0x14338718a: checks a window flag (`test byte [rax+0x26],0x20`, `cmp byte [rax+0x296],0`),
  confirms the HWND is its own root (`GetAncestor(hwnd, 2)`), stores **2** in a local and calls
  `DwmSetWindowAttribute(hwnd, 38, &value, 4)` — 38 = DWMWA_SYSTEMBACKDROP_TYPE, 2 = Mica.
- 0x143a296d3: second `DwmSetWindowAttribute(hwnd, 38, &value, 4)` (value from a local) after reading
  the window rect.
- Strings table 0x14ba12d80: backgroundMaterial names "acrylic", "mica", "tabbed" (DWM values 3, 2, 4).
The rebuild offers the same materials (Fondo → Vidrio del sistema) with the same call on a
transparent window, plus attribute 20 (dark mode) to match the theme. The original app's own
JavaScript (main.cjs) does not set backgroundMaterial, so it is off by default.

## Liquid glass (new, from the person's request)
Panels sample a blurred copy of the wallpaper under them, add a tint at the chosen opacity,
a soft shadow, a specular rim brighter at the top and a top sheen.

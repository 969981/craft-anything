# Reviewing the Italian localisation

[Italian documentation index](README.md) · [PR #2601](https://github.com/storytold/craft-anything/pull/2601)

This guide gives reviewers the terminology choices, checks and source context needed to review
this Italian localisation. It is written in English for upstream maintainers. The translated
reference guides are in Italian. UI wording is AI-assisted; a native-speaker review has **not**
been claimed.

## Scope and invariants

The UI wording pass changes 219 existing Italian values against `eef22259`, preserving all
1,539 English source keys, ordering, placeholders, escapes and report filenames. No dependency,
workflow, language-registry or runtime-translation changes are included. The saved-builder
replacement notice uses the Italian template; the CLI/MCP contract stays English. Existing
tests are preserved; the replacement-notice test also checks the Italian expected template.

The 148 translations in
[`r2.9-awaiting-draft.tsv`](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv)
are **all commented out**. They are reviewable proposals, not active coverage. They cover all
144 entries in [`awaiting.txt`](../../crates/ui-egui/src/i18n/awaiting.txt), plus the Raw agent stream
and Accessibility floor Settings titles and their descriptions. The final table links every
proposal to its catalog row and at least one source location in the source revision `58918ca`.

## Terminology for native review

| Keep in English | Italian wording around it |
|---|---|
| Clean room, Deep | Name the two modes consistently; do not translate as camera bianca or approfondita. |
| AI, coding agent, agent | Use AI consistently; preserve product names and literal builder names. |
| build, builder | Feminine “la build”, masculine “il builder”; avoid the misleading label “Costruisce subito” for concurrency. |
| engine, tool, provider, target, workbench, runtime | Preserve the technical name; translate ordinary actions and explanations. |
| decompiler, disassembler, focus, Log | Preserve technical meaning, especially keyboard focus and decompiler actions. |
| Command ids, filenames, shortcuts, placeholders | Copy exactly; never translate generated report filenames or `{saved}`/`{used}`. |

Check especially “Build simultanee”, “Ipotesi plausibile”, “Rimuovi uno script Frida dalla
sessione” and the saved-builder notice. “Hold to the floor” refers to minimum accessibility
requirements, not a physical floor. Review long instructions for approvals, browser sign-in,
local/private servers and retry/queue behaviour, not only short labels.

## Reproduce the checks

The following checks passed locally on Linux for source content `58918ca`:

```sh
cargo +stable test -p craft-anything-ui-egui --locked --no-fail-fast
cargo +stable clippy -p craft-anything-ui-egui --all-targets --locked -- -D warnings
cargo +stable xtask fmt --check
cargo +stable xtask layers
cargo +stable xtask locks
cargo +stable xtask i18n-coverage
cargo +stable xtask secrets
git diff --check
```

The complete UI crate suite passed without failures; the pre-existing ignored test was retained.
The coverage scanner reports 144 awaiting entries per main catalog and does not detect the four
Settings-row strings passed through `settings_row`. Passing coverage is not a claim that these
148 strings are translated in the running app. Static review also checked active key parity
across 14 catalogs, placeholder multiplicity, newline escapes, ellipses and whitespace. The follow-up adds documentation and fixes two selectors in the snapshot example: the
language dropdown uses the selected language name, and Help uses its translated label. No
application logic changes. The example is rebuilt and checked with Clippy; Italian scenes and
the two previously blocked English scenes are exercised.

## Extended snapshot reproduction

The snapshot example previously stopped with `No nodes found` when `--lang it` reached the
language dropdown, because it searched for “English”; the Help scene also searched for an
untranslated label. The two selectors now follow the actual language. After that change, all
47 snapshot scenes completed at 1440×1000 in both dark and Studio Light themes (94 images),
with paired accessibility trees from the temporary local instrumentation. Contact-sheet
review covered the rendered scenes; the dropdown, Help and first-run AI scenes were also
inspected full size. The English dropdown and Help scenes completed too.

```sh
cargo +stable build -p craft-anything-ui-egui --example snapshot --locked
cargo +stable clippy -p craft-anything-ui-egui --example snapshot --locked -- -D warnings
cargo +stable run -p craft-anything-ui-egui --example snapshot -- --lang it --out-dir target/snapshots/it-dark --width 1440 --height 1000 --scale 1
cargo +stable run -p craft-anything-ui-egui --example snapshot -- --lang it --light --out-dir target/snapshots/it-light --width 1440 --height 1000 --scale 1
```

Some language names in the dropdown show missing-glyph boxes in this local build because it
was built without optional craft-fonts. Italian text renders; the translated localisation
guide explains the font setup needed for other scripts. Raw demo prompts and AI results keep
their source language. These are documented limits, not claims of complete UI translation.

## Visual and accessibility evidence

These screenshots are original renders of Craft Anything at source revision `58918ca`, produced
on Linux with the repository's egui_kittest snapshot scenes, `--scale 1`, at 900×1000.
The same scenes were inspected at 1440×1000. A temporary local copy of the snapshot example
also recorded each scene's accessibility tree; that instrumentation is not product code.
Only sample project data from the repository's demo scenes is shown. Existing bundled fonts
and icons retain their repository licences; no external screenshots or new font assets are used.

| Scene | Screenshot / finding | Accessibility-tree observation |
|---|---|---|
| Simple Settings → Builds | [Italian](images/settings-builds-it-900.png): revised labels fit; pending Accessibility floor text remains English. | “Build simultanee” and value 2 are exposed; pending English text is also present. |
| Builder replacement | [Italian](images/builder-replacement-it-900.png): complete notice wraps inside its card. | Complete Italian notice contains literal “Previous AI” and “Claude”; the close button is named “Chiudi”. |
| Advanced Settings | [Italian](images/advanced-settings-it-900.png) and [English](images/advanced-settings-en-900.png): filename/title-bar overlap exists in both at 900 px. | Both trees were read; no claim that this pre-existing layout defect is fixed by translation. |

![Italian build settings at 900 pixels](images/settings-builds-it-900.png)

![Italian builder replacement notice at 900 pixels](images/builder-replacement-it-900.png)

The revised labels and notice fit the inspected scenes. This is not native screen-reader,
keyboard-navigation or contrast certification. Other UI screens, native file dialogs,
Windows/macOS rendering and live provider sessions remain unverified here.

## Coordinated activation: maintainer decision

The existing
[`catalogs_are_valid_and_have_matching_keys`](../../crates/ui-egui/src/i18n.rs#L189)
test requires the same source-key set across the 14 main catalogs. Italian-only active additions
would fail it. This contribution keeps that test intact and does not manufacture translations
for other languages.

Once the maintainers choose the coordinated catalog batch and reviewers approve wording:

1. Add matching keys through the current app-local translation workflow in every main catalog,
   with the relevant language contributors' translations. Use dedicated per-change files,
   keeping duplicate keys out of each language folder.
2. Activate the reviewed Italian rows and remove the corresponding commented proposals so
   there is one maintained Italian value per key.
3. Remove a known awaiting entry only when all catalogs contain it, as required by the coverage
   command. Keep incomplete batches in review; do not change the matching-key test to bypass it.
4. Include the four Settings-row strings in a coordinated coverage-scanner follow-up; do not
   put them in `awaiting.txt` while the scanner cannot see them.
5. Run catalog and coverage checks again, render affected screens in both themes and narrow
   windows, and obtain native-language/platform reviews before claiming full coverage.

The future craft-i18n cutover is a separate upstream decision. This package follows the existing
app-local catalog workflow; it does not initiate that migration.

## Documentation and remaining limits

The index links the translated operational guides and pins their English source revisions.
Commands, API names, tool ids, config examples, version numbers and schema names remain English.
Historical test statements in translated guides are attributed to their source; they are not
new test results. Original licences and schema files remain authoritative.

`STATUS.md`, `ROADMAP.md`, `roadmap-history.md` and `pitfalls.md` remain the canonical English
project-status and historical records. This package translates operational reference guides,
not those continuously changing ledgers. The index links them directly. No “entire project
translated” claim is made. Do not publish a release, merge the PR, change workflow security or
mark native-speaker/platform checks as done on the basis of this guide.

## Pending translations and source context

All rows below are inactive. Source line links refer to `58918ca`; later source changes can move
them. The English key, not a line number, is the stable identity. The linked TSV is the editable
translation proposal; this table is the review navigation for the same batch.

| English source key | Italian proposal | Review row | Source context |
|---|---|---|---|
| Open in its own window | Apri in una finestra separata | [TSV:5](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L5) | [activity_box.rs:171](../../crates/ui-egui/src/activity_box.rs#L171) |
| Copy these lines | Copia queste righe | [TSV:6](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L6) | [activity_box.rs:175](../../crates/ui-egui/src/activity_box.rs#L175) |
| Wrap long lines | Manda a capo le righe lunghe | [TSV:7](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L7) | [activity_box.rs:181](../../crates/ui-egui/src/activity_box.rs#L181) |
| Drag to change the height | Trascina per modificare l'altezza | [TSV:8](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L8) | [activity_box.rs:198](../../crates/ui-egui/src/activity_box.rs#L198) |
| {name}: build activity | {name}: attività della build | [TSV:9](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L9) | [activity_box.rs:236](../../crates/ui-egui/src/activity_box.rs#L236) |
| {name} is turned off. Turn it on or choose another AI. | {name} è disattivata. Attivala o scegli un’altra AI. | [TSV:10](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L10) | [chat.rs:408](../../crates/ui-egui/src/chat.rs#L408) |
| Choose another AI | Scegli un’altra AI | [TSV:11](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L11) | [chat.rs:417](../../crates/ui-egui/src/chat.rs#L417) |
| Requests per minute | Richieste al minuto | [TSV:12](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L12) | [settings_ui.rs:877](../../crates/ui-egui/src/settings_ui.rs#L877) |
| Set request rate | Imposta il limite di richieste | [TSV:13](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L13) | [builders.rs:311](../../crates/ui-egui/src/builders.rs#L311) |
| Set to 0 for no limit. | Imposta 0 per non applicare limiti. | [TSV:14](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L14) | [settings_ui.rs:880](../../crates/ui-egui/src/settings_ui.rs#L880) |
| Enter a whole number, or 0 for no limit. | Inserisci un numero intero, oppure 0 per non applicare limiti. | [TSV:15](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L15) | [settings_ui.rs:890](../../crates/ui-egui/src/settings_ui.rs#L890) |
| Builder's tools | Tool del builder | [TSV:16](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L16) | [settings_ui.rs:853](../../crates/ui-egui/src/settings_ui.rs#L853) |
| Auto: building tools only below a 64k window, every tool from there. | Auto: solo i tool di build con una finestra inferiore a 64k; tutti i tool da 64k in su. | [TSV:17](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L17) | [settings_ui.rs:839](../../crates/ui-egui/src/settings_ui.rs#L839) |
| Auto: every tool, as this AI is a paid service. | Auto: tutti i tool, perché questa AI è un servizio a pagamento. | [TSV:18](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L18) | [settings_ui.rs:841](../../crates/ui-egui/src/settings_ui.rs#L841) |
| Change a builder's tools | Cambia i tool di un builder | [TSV:19](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L19) | [builders.rs:320](../../crates/ui-egui/src/builders.rs#L320) |
| That folder's name has characters Craft Anything can't read. Pick another folder. | Il nome di quella cartella contiene caratteri che Craft Anything non può leggere. Scegli un’altra cartella. | [TSV:20](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L20) | [game_files.rs:313](../../crates/ui-egui/src/game_files.rs#L313) |
| Does the site show more once you're signed in? | Il sito mostra altri contenuti dopo l’accesso? | [TSV:21](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L21) | [make.rs:492](../../crates/ui-egui/src/make.rs#L492) |
| Sign in to this site | Accedi a questo sito | [TSV:22](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L22) | [make.rs:501](../../crates/ui-egui/src/make.rs#L501) |
| A browser window opens: sign in there yourself, then close it. Craft Anything never sees your password. The sign-in is kept on this computer and used when this site is studied. | Si apre una finestra del browser: accedi lì, poi chiudila. Craft Anything non vede mai la tua password. L’accesso viene conservato su questo computer e usato quando il sito viene studiato. | [TSV:23](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L23) | [make.rs:497](../../crates/ui-egui/src/make.rs#L497) |
| Sign in in the browser window that opened, then close it. | Accedi nella finestra del browser appena aperta, poi chiudila. | [TSV:24](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L24) | [make.rs:481](../../crates/ui-egui/src/make.rs#L481) |
| Stop waiting | Interrompi l’attesa | [TSV:25](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L25) | [lib.rs:1365](../../crates/ui-egui/src/lib.rs#L1365) · [make.rs:482](../../crates/ui-egui/src/make.rs#L482) |
| Finish signing in to the site first. | Prima completa l’accesso al sito. | [TSV:26](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L26) | [make.rs:168](../../crates/ui-egui/src/make.rs#L168) · [project.rs:112](../../crates/ui-egui/src/project.rs#L112) |
| Couldn't sign in to the site. | Impossibile accedere al sito. | [TSV:27](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L27) | [lib.rs:1371](../../crates/ui-egui/src/lib.rs#L1371) |
| The sign-in window was closed. Studies of this site will use what it saved. | La finestra di accesso è stata chiusa. Lo studio di questo sito userà i dati di accesso salvati. | [TSV:28](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L28) | [make.rs:530](../../crates/ui-egui/src/make.rs#L530) |
| Your sign-in was saved, but the site still asks you to sign in. Sign in again and choose "remember me" if the site offers it. | L’accesso è stato salvato, ma il sito chiede ancora di accedere. Accedi di nuovo e scegli «Ricordami» se il sito lo propone. | [TSV:29](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L29) | [make.rs:525](../../crates/ui-egui/src/make.rs#L525) |
| Your sign-in was saved, but opening the site again to check it didn't work. | L’accesso è stato salvato, ma non è stato possibile riaprire il sito per verificarlo. | [TSV:30](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L30) | [make.rs:527](../../crates/ui-egui/src/make.rs#L527) |
| The sign-in window was open too long, so it was closed. What it had saved is kept. | La finestra di accesso è rimasta aperta troppo a lungo ed è stata chiusa. I dati già salvati vengono conservati. | [TSV:31](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L31) | [make.rs:522](../../crates/ui-egui/src/make.rs#L522) |
| Stopped waiting for the sign-in window. What it had saved is kept. | Attesa della finestra di accesso interrotta. I dati già salvati vengono conservati. | [TSV:32](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L32) | [make.rs:523](../../crates/ui-egui/src/make.rs#L523) |
| Stopped the sign-in. | Accesso interrotto. | [TSV:33](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L33) | [lib.rs:1367](../../crates/ui-egui/src/lib.rs#L1367) |
| From your request: | Dalla tua richiesta: | [TSV:34](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L34) | [make.rs:488](../../crates/ui-egui/src/make.rs#L488) |
| A sign-in is saved for this site, and studies of it use it. | Per questo sito è stato salvato un accesso, che viene usato durante lo studio. | [TSV:35](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L35) | [make.rs:492](../../crates/ui-egui/src/make.rs#L492) |
| The window opens with the saved sign-in; what you leave when you close it replaces it. To use another account, sign out on the site there first. | La finestra si apre con l’accesso salvato; i dati presenti alla chiusura sostituiscono quelli precedenti. Per usare un altro account, prima esci dall’account sul sito. | [TSV:36](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L36) | [make.rs:495](../../crates/ui-egui/src/make.rs#L495) |
| Forget the saved sign-in | Rimuovi l’accesso salvato | [TSV:37](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L37) | [site_sign_in.rs:383](../../crates/engine/src/tools/site_sign_in.rs#L383) · [make.rs:507](../../crates/ui-egui/src/make.rs#L507) |
| Studies of this site start signed out again. | Lo studio di questo sito ripartirà senza un accesso salvato. | [TSV:38](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L38) | [lib.rs:1376](../../crates/ui-egui/src/lib.rs#L1376) · [make.rs:508](../../crates/ui-egui/src/make.rs#L508) |
| Forgot the saved sign-in. Studies of this site start signed out again. | Accesso salvato rimosso. Lo studio di questo sito ripartirà senza un accesso salvato. | [TSV:39](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L39) | [lib.rs:1376](../../crates/ui-egui/src/lib.rs#L1376) |
| No sign-in was saved, so there was nothing to forget. | Non c’era alcun accesso salvato da rimuovere. | [TSV:40](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L40) | [lib.rs:1378](../../crates/ui-egui/src/lib.rs#L1378) |
| Couldn't forget the sign-in. | Impossibile rimuovere l’accesso salvato. | [TSV:41](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L41) | [lib.rs:1383](../../crates/ui-egui/src/lib.rs#L1383) |
| Wait until the new project is made. | Attendi la creazione del nuovo progetto. | [TSV:42](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L42) | [make.rs:500](../../crates/ui-egui/src/make.rs#L500) |
| This project's usage record couldn't be read, so what its builds spent isn't known. | Impossibile leggere il registro di utilizzo di questo progetto: la spesa delle sue build non è nota. | [TSV:43](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L43) | [usage.rs:97](../../crates/ui-egui/src/usage.rs#L97) |
| Arguments in square brackets must be a list of quoted words, like ["--port", "8080"]. Or leave out the brackets and separate them with spaces. | Gli argomenti tra parentesi quadre devono essere un elenco di parole tra virgolette, per esempio ["--port", "8080"]. In alternativa, ometti le parentesi e separali con spazi. | [TSV:44](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L44) | [settings_ui.rs:1709](../../crates/ui-egui/src/settings_ui.rs#L1709) |
| Search project files | Cerca nei file del progetto | [TSV:45](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L45) | [build_tools.rs:70](../../crates/engine/src/tools/build_tools.rs#L70) |
| Starts it and reads its tools, without adding it. | Lo avvia e ne legge i tool, senza aggiungerlo. | [TSV:46](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L46) | [settings_ui.rs:1725](../../crates/ui-egui/src/settings_ui.rs#L1725) |
| Test a plugin | Prova un plugin | [TSV:47](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L47) | [setup_tools.rs:95](../../crates/engine/src/tools/setup_tools.rs#L95) · [settings_ui.rs:1728](../../crates/ui-egui/src/settings_ui.rs#L1728) |
| It answered, with no tools. | Ha risposto, senza tool. | [TSV:48](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L48) | [lib.rs:1338](../../crates/ui-egui/src/lib.rs#L1338) |
| It answered with {n} tools: {names}. | Ha risposto con {n} tool: {names}. | [TSV:49](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L49) | [lib.rs:1339](../../crates/ui-egui/src/lib.rs#L1339) |
| The plugin's test failed. | La prova del plugin non è riuscita. | [TSV:50](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L50) | [lib.rs:1344](../../crates/ui-egui/src/lib.rs#L1344) |
| This run used {tokens}, {cost}. | Questa esecuzione ha usato {tokens}, {cost}. | [TSV:51](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L51) | [usage.rs:212](../../crates/ui-egui/src/usage.rs#L212) |
| This run used {tokens}. Its cost isn't known: not every turn reported its own. | Questa esecuzione ha usato {tokens}. Il costo non è noto: non tutti i turni hanno comunicato il proprio. | [TSV:52](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L52) | [usage.rs:210](../../crates/ui-egui/src/usage.rs#L210) |
| This run's builder didn't report how many tokens it used. | Il builder di questa esecuzione non ha comunicato quanti token ha usato. | [TSV:53](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L53) | [usage.rs:206](../../crates/ui-egui/src/usage.rs#L206) |
| Take a sound out of an Unreal game | Estrai un suono da un gioco Unreal | [TSV:54](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L54) | [game_unreal_sound.rs:17](../../crates/engine/src/tools/game_unreal_sound.rs#L17) |
| Hold to the floor | Rispetta i requisiti minimi | [TSV:55](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L55) | [settings_ui.rs:1497](../../crates/ui-egui/src/settings_ui.rs#L1497) |
| {program} (or its path on {host}) | {program} (o il suo percorso su {host}) | [TSV:56](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L56) | [settings_ui.rs:1177](../../crates/ui-egui/src/settings_ui.rs#L1177) |
| Chat AI | AI per la chat | [TSV:57](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L57) | [settings_ui.rs:605](../../crates/ui-egui/src/settings_ui.rs#L605) |
| Use for chat | Usa per la chat | [TSV:58](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L58) | [settings_ui.rs:932](../../crates/ui-egui/src/settings_ui.rs#L932) |
| Builder for a new run: {name} | Builder per una nuova esecuzione: {name} | [TSV:59](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L59) | [settings_ui.rs:565](../../crates/ui-egui/src/settings_ui.rs#L565) |
| No builder available for a new run. | Nessun builder disponibile per una nuova esecuzione. | [TSV:60](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L60) | [settings_ui.rs:565](../../crates/ui-egui/src/settings_ui.rs#L565) |
| Builds aren't counted while this record can't be read. | Le build non vengono conteggiate finché questo registro non è leggibile. | [TSV:61](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L61) | [project.rs:1565](../../crates/ui-egui/src/project.rs#L1565) |
| Set it aside and count again | Metti da parte il registro e riprendi il conteggio | [TSV:62](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L62) | [project.rs:1572](../../crates/ui-egui/src/project.rs#L1572) |
| Moves usage.json aside as usage.unreadable.json in the project folder and starts a new record. Builds from now on are counted; earlier ones aren't included. | Sposta usage.json in usage.unreadable.json nella cartella del progetto e avvia un nuovo registro. Le build successive vengono conteggiate; quelle precedenti non sono incluse. | [TSV:63](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L63) | [project.rs:1573](../../crates/ui-egui/src/project.rs#L1573) |
| Count the usage again | Riprendi il conteggio dell’utilizzo | [TSV:64](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L64) | [project.rs:1133](../../crates/ui-egui/src/project.rs#L1133) |
| Set aside as usage.unreadable.json. Builds are counted again from now. | Registro spostato in usage.unreadable.json. Il conteggio delle build riparte da ora. | [TSV:65](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L65) | [project.rs:1146](../../crates/ui-egui/src/project.rs#L1146) |
| Couldn't set the usage record aside. | Impossibile mettere da parte il registro di utilizzo. | [TSV:66](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L66) | [project.rs:1149](../../crates/ui-egui/src/project.rs#L1149) |
| at least {n} | almeno {n} | [TSV:67](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L67) | [usage.rs:66](../../crates/ui-egui/src/usage.rs#L66) |
| Counted again since an unreadable usage record was set aside (usage.unreadable.json): earlier builds aren't included. | Conteggio ripreso dopo aver messo da parte un registro illeggibile (usage.unreadable.json): le build precedenti non sono incluse. | [TSV:68](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L68) | [usage.rs:102](../../crates/ui-egui/src/usage.rs#L102) |
| Count a project's usage again | Riprendi il conteggio dell’utilizzo di un progetto | [TSV:69](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L69) | [project_tools.rs:193](../../crates/engine/src/tools/project_tools.rs#L193) |
| A newer version of Ghidra is available. | È disponibile una versione più recente di Ghidra. | [TSV:70](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L70) | [engine_ui.rs:450](../../crates/ui-egui/src/engine_ui.rs#L450) |
| Needs a newer Java | Richiede una versione più recente di Java | [TSV:71](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L71) | [engine_ui.rs:454](../../crates/ui-egui/src/engine_ui.rs#L454) |
| Install incomplete | Installazione incompleta | [TSV:72](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L72) | [engine_ui.rs:458](../../crates/ui-egui/src/engine_ui.rs#L458) |
| Unsupported version | Versione non supportata | [TSV:73](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L73) | [engine_ui.rs:462](../../crates/ui-egui/src/engine_ui.rs#L462) |
| Get Ghidra {version} | Ottieni Ghidra {version} | [TSV:74](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L74) | [engine_ui.rs:451](../../crates/ui-egui/src/engine_ui.rs#L451) |
| Ghidra's install is incomplete. | L’installazione di Ghidra è incompleta. | [TSV:75](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L75) | [engine_ui.rs:458](../../crates/ui-egui/src/engine_ui.rs#L458) |
| An older Ghidra is installed and still works. Craft Anything can bring Ghidra {version} and the Java runtime it needs (about {mb} MB) in beside it, in its own folder. Nothing else on your computer changes. | È installata una versione precedente di Ghidra, ancora funzionante. Craft Anything può affiancarle Ghidra {version} e il runtime Java necessario (circa {mb} MB), in una cartella separata. Il resto del computer non cambia. | [TSV:76](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L76) | [engine_ui.rs:280](../../crates/ui-egui/src/engine_ui.rs#L280) |
| Your reply to ‘{question}’ is saved, but its delivery isn't confirmed: {reply} | La tua risposta a «{question}» è salvata, ma la consegna non è confermata: {reply} | [TSV:77](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L77) | [feed.rs:280](../../crates/engine/src/feed.rs#L280) · [project.rs:57](../../crates/ui-egui/src/project.rs#L57) |
| Retry these words while the question is still waiting. If it has ended, keep them for your next message. | Invia di nuovo questo testo mentre la domanda è ancora in attesa. Se si è conclusa, conservalo per il prossimo messaggio. | [TSV:78](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L78) | [feed.rs:281](../../crates/engine/src/feed.rs#L281) · [project.rs:59](../../crates/ui-egui/src/project.rs#L59) |
| Delivery status couldn't be confirmed: {reason} | Impossibile confermare lo stato della consegna: {reason} | [TSV:79](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L79) | [feed.rs:282](../../crates/engine/src/feed.rs#L282) · [project.rs:60](../../crates/ui-egui/src/project.rs#L60) |
| Send the answer | Invia la risposta | [TSV:80](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L80) | [project.rs:373](../../crates/ui-egui/src/project.rs#L373) |
| Read the conversation | Leggi la conversazione | [TSV:81](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L81) | [project.rs:427](../../crates/ui-egui/src/project.rs#L427) |
| Reading the conversation | Lettura della conversazione | [TSV:82](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L82) | [project.rs:1596](../../crates/ui-egui/src/project.rs#L1596) |
| Sending your answer… | Invio della tua risposta… | [TSV:83](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L83) | [project.rs:2040](../../crates/ui-egui/src/project.rs#L2040) |
| UI scale | Scala dell’interfaccia | [TSV:84](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L84) | [settings_ui.rs:354](../../crates/ui-egui/src/settings_ui.rs#L354) |
| UI scale percentage | Scala dell’interfaccia in percentuale | [TSV:85](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L85) | [settings_ui.rs:377](../../crates/ui-egui/src/settings_ui.rs#L377) |
| Reset UI scale | Ripristina la scala dell’interfaccia | [TSV:86](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L86) | [settings_ui.rs:381](../../crates/ui-egui/src/settings_ui.rs#L381) |
| {name} can't be attached: a message takes videos up to 100 MB. | {name} non può essere allegato: un messaggio accetta video fino a 100 MB. | [TSV:87](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L87) | [workspace.rs:1715](../../crates/engine/src/workspace.rs#L1715) · [project.rs:730](../../crates/ui-egui/src/project.rs#L730) |
| Attach pictures or videos | Allega immagini o video | [TSV:88](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L88) | [lib.rs:1485](../../crates/ui-egui/src/lib.rs#L1485) · [project.rs:2311](../../crates/ui-egui/src/project.rs#L2311) |
| Pictures and videos | Immagini e video | [TSV:89](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L89) | [workspace.rs:1243](../../crates/engine/src/workspace.rs#L1243) · [lib.rs:1486](../../crates/ui-egui/src/lib.rs#L1486) · [project.rs:2516](../../crates/ui-egui/src/project.rs#L2516) |
| Videos | Video | [TSV:90](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L90) | [lib.rs:1488](../../crates/ui-egui/src/lib.rs#L1488) |
| Attach pictures or videos (or drop them here; paste pictures) | Allega immagini o video (oppure trascinali qui; puoi incollare le immagini) | [TSV:91](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L91) | [project.rs:2311](../../crates/ui-egui/src/project.rs#L2311) |
| The builder gets videos as files, not as pictures of their frames. | Il builder riceve i video come file, non come immagini dei singoli fotogrammi. | [TSV:92](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L92) | [prompt_box.rs:215](../../crates/ui-egui/src/prompt_box.rs#L215) |
| (1 video attached) | (1 video allegato) | [TSV:93](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L93) | [prompt_box.rs:408](../../crates/ui-egui/src/prompt_box.rs#L408) |
| ({n} videos attached) | ({n} video allegati) | [TSV:94](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L94) | [prompt_box.rs:422](../../crates/ui-egui/src/prompt_box.rs#L422) |
| (1 picture and 1 video attached) | (1 immagine e 1 video allegati) | [TSV:95](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L95) | [project.rs:3454](../../crates/ui-egui/src/project.rs#L3454) · [prompt_box.rs:408](../../crates/ui-egui/src/prompt_box.rs#L408) |
| ({n} pictures and 1 video attached) | ({n} immagini e 1 video allegati) | [TSV:96](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L96) | [prompt_box.rs:424](../../crates/ui-egui/src/prompt_box.rs#L424) |
| (1 picture and {n} videos attached) | (1 immagine e {n} video allegati) | [TSV:97](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L97) | [prompt_box.rs:425](../../crates/ui-egui/src/prompt_box.rs#L425) |
| ({p} pictures and {v} videos attached) | ({p} immagini e {v} video allegati) | [TSV:98](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L98) | [prompt_box.rs:426](../../crates/ui-egui/src/prompt_box.rs#L426) |
| Copy this entry | Copia questa voce | [TSV:99](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L99) | [raw_view.rs:164](../../crates/ui-egui/src/raw_view.rs#L164) |
| Longer than shown here: Copy takes all of it. | Il testo è più lungo di quello mostrato: Copia lo prende per intero. | [TSV:100](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L100) | [raw_view.rs:173](../../crates/ui-egui/src/raw_view.rs#L173) |
| Nothing here with these filters. | Nessun risultato con questi filtri. | [TSV:101](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L101) | [raw_view.rs:123](../../crates/ui-egui/src/raw_view.rs#L123) |
| Nothing recorded yet | Ancora nessuna registrazione | [TSV:102](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L102) | [raw_view.rs:79](../../crates/ui-egui/src/raw_view.rs#L79) |
| Show the Raw tab | Mostra la scheda Raw | [TSV:103](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L103) | [settings_ui.rs:391](../../crates/ui-egui/src/settings_ui.rs#L391) |
| What an AI is sent and sends back shows here as it happens: messages, tool calls with their JSON, tool results and summaries. Secrets are hidden. It stays on this computer. | Qui compare in tempo reale ciò che viene inviato a un’AI e ciò che restituisce: messaggi, chiamate ai tool con il loro JSON, risultati dei tool e riepiloghi. I segreti vengono nascosti. Tutto resta su questo computer. | [TSV:104](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L104) | [raw_view.rs:80](../../crates/ui-egui/src/raw_view.rs#L80) |
| cut to fit | tagliato per adattarlo | [TSV:105](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L105) | [game_files.rs:59](../../crates/ui-egui/src/game_files.rs#L59) · [raw_view.rs:162](../../crates/ui-egui/src/raw_view.rs#L162) |
| failed | non riuscito | [TSV:106](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L106) | [failure_log.rs:1](../../crates/engine/src/failure_log.rs#L1) · [feed.rs:327](../../crates/engine/src/feed.rs#L327) · [delivery.rs:129](../../crates/engine/src/inbox/delivery.rs#L129) |
| showing the newest {n} | mostrati i {n} più recenti | [TSV:107](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L107) | [raw_view.rs:117](../../crates/ui-egui/src/raw_view.rs#L117) |
| streaming | streaming | [TSV:108](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L108) | [feed.rs:98](../../crates/engine/src/feed.rs#L98) · [target.rs:12](../../crates/engine/src/target.rs#L12) · [electron_fuse_tools.rs:169](../../crates/engine/src/tools/electron_fuse_tools.rs#L169) |
| succeeded | riuscito | [TSV:109](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L109) | [pins.rs:936](../../crates/engine/src/pins.rs#L936) · [artifact_tools.rs:577](../../crates/engine/src/tools/artifact_tools.rs#L577) · [build_tools.rs:559](../../crates/engine/src/tools/build_tools.rs#L559) |
| {n} entries, {kb} KB kept | {n} voci, {kb} KB conservati | [TSV:110](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L110) | [raw_view.rs:110](../../crates/ui-egui/src/raw_view.rs#L110) |
| {n} older ones let go | {n} voci precedenti eliminate | [TSV:111](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L111) | [raw_view.rs:113](../../crates/ui-egui/src/raw_view.rs#L113) |
| Free models have their own daily request limits and can be busy. | I modelli gratuiti hanno propri limiti giornalieri di richieste e possono essere occupati. | [TSV:112](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L112) | [model_pick.rs:129](../../crates/ui-egui/src/model_pick.rs#L129) |
| This model can't call tools, so builds ask it in plain text, which works less well. | Questo modello non può chiamare tool: per le build le richieste vengono inviate come testo semplice, con risultati meno efficaci. | [TSV:113](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L113) | [model_pick.rs:132](../../crates/ui-egui/src/model_pick.rs#L132) |
| Its context window is only {tokens} tokens, so long builds may not fit. | La sua finestra di contesto è di soli {tokens} token: le build lunghe potrebbero non rientrarvi. | [TSV:114](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L114) | [model_pick.rs:135](../../crates/ui-egui/src/model_pick.rs#L135) |
| {n} models found, {free} free | {n} modelli trovati, {free} gratuiti | [TSV:115](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L115) | [model_pick.rs:352](../../crates/ui-egui/src/model_pick.rs#L352) |
| free | gratuito | [TSV:116](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L116) | [inbox.rs:28](../../crates/engine/src/inbox.rs#L28) · [lib.rs:187](../../crates/engine/src/lib.rs#L187) · [pins.rs:52](../../crates/engine/src/pins.rs#L52) |
| no tools | senza tool | [TSV:117](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L117) | [wasm_plugins.rs:259](../../crates/engine/src/wasm_plugins.rs#L259) · [lib.rs:1338](../../crates/ui-egui/src/lib.rs#L1338) · [model_pick.rs:311](../../crates/ui-egui/src/model_pick.rs#L311) |
| Coding agents | Coding agent | [TSV:118](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L118) | [detect_tabs.rs:4](../../crates/ui-egui/src/detect_tabs.rs#L4) · [settings_ui.rs:2931](../../crates/ui-egui/src/settings_ui.rs#L2931) |
| Many sign in with your own subscription, so no key is needed. | Molti usano il tuo abbonamento per l’accesso, quindi non serve una chiave. | [TSV:119](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L119) | [detect_tabs.rs:36](../../crates/ui-egui/src/detect_tabs.rs#L36) |
| An API key, billed per use, or a model server such as llama.cpp. | Una chiave API, con addebito a consumo, oppure un server di modelli come llama.cpp. | [TSV:120](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L120) | [detect_tabs.rs:37](../../crates/ui-egui/src/detect_tabs.rs#L37) |
| Nothing can build yet: install a coding agent such as Claude Code, Codex or Gemini CLI and sign in to it once (many sign in with your own subscription, so no API key is needed), or add an API key below. | Non è ancora possibile avviare build: installa un coding agent come Claude Code, Codex o Gemini CLI e accedi una volta (molti usano il tuo abbonamento e non richiedono una chiave API), oppure aggiungi una chiave API qui sotto. | [TSV:121](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L121) | [first_run.rs:173](../../crates/ui-egui/src/first_run.rs#L173) |
| Install a coding agent such as Claude Code, Codex or Gemini CLI and sign in to it once, then press Look again. Many sign in with your own subscription, so no API key is needed. Or add any engine that speaks the OpenAI API, such as llama.cpp, or a hosted service with its key. | Installa un coding agent come Claude Code, Codex o Gemini CLI, accedi una volta e premi Cerca di nuovo. Molti usano il tuo abbonamento e non richiedono una chiave API. Oppure aggiungi un engine compatibile con l’API OpenAI, come llama.cpp, o un servizio in hosting con la relativa chiave. | [TSV:122](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L122) | [first_run.rs:219](../../crates/ui-egui/src/first_run.rs#L219) |
| Building needs a coding agent on this computer (Claude Code, Codex or Gemini CLI: install one and sign in to it once in its own window). Many sign in with your own subscription, so no API key is needed. Or add an AI with an API key. Craft Anything never sees your account. | Per le build serve un coding agent su questo computer (Claude Code, Codex o Gemini CLI: installane uno e accedi una volta nella sua finestra). Molti usano il tuo abbonamento e non richiedono una chiave API. In alternativa, aggiungi un’AI con una chiave API. Craft Anything non vede mai il tuo account. | [TSV:123](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L123) | [builders.rs:454](../../crates/ui-egui/src/builders.rs#L454) |
| Nothing found yet. We look for coding agents (Claude Code, Codex, Gemini CLI: many need no API key once you sign in), API keys and local model servers (llama.cpp, LM Studio). One on another port or computer can be added on the Custom endpoint tab. | Ancora nessun risultato. Cerchiamo coding agent (Claude Code, Codex, Gemini CLI: molti non richiedono una chiave API dopo l’accesso), chiavi API e server di modelli locali (llama.cpp, LM Studio). Per aggiungerne uno su un’altra porta o un altro computer, usa la scheda Endpoint personalizzato. | [TSV:124](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L124) | [settings_ui.rs:1121](../../crates/ui-egui/src/settings_ui.rs#L1121) |
| Subscription sign-in | Accesso con abbonamento | [TSV:125](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L125) | [settings_ui.rs:532](../../crates/ui-egui/src/settings_ui.rs#L532) |
| Your own server | Il tuo server | [TSV:126](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L126) | [settings_ui.rs:534](../../crates/ui-egui/src/settings_ui.rs#L534) |
| The app's own sign-in | L’accesso dell’app | [TSV:127](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L127) | [settings_ui.rs:535](../../crates/ui-egui/src/settings_ui.rs#L535) |
| Uses your plan's limits; requests aren't billed to an API key. | Usa i limiti del tuo piano; le richieste non vengono addebitate a una chiave API. | [TSV:128](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L128) | [settings_ui.rs:532](../../crates/ui-egui/src/settings_ui.rs#L532) |
| Each request is billed to the key's account. | Ogni richiesta viene addebitata all’account della chiave. | [TSV:129](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L129) | [settings_ui.rs:533](../../crates/ui-egui/src/settings_ui.rs#L533) |
| Runs on a server you control; no account is billed. | Funziona su un server sotto il tuo controllo; nessun account riceve addebiti. | [TSV:130](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L130) | [settings_ui.rs:534](../../crates/ui-egui/src/settings_ui.rs#L534) |
| Uses whatever the app is signed in with: a plan or a key. Check it to find out which. | Usa l’accesso configurato nell’app: un piano o una chiave. Controlla l’app per verificarlo. | [TSV:131](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L131) | [settings_ui.rs:535](../../crates/ui-egui/src/settings_ui.rs#L535) |
| Account: {account} | Account: {account} | [TSV:132](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L132) | [settings_ui.rs:520](../../crates/ui-egui/src/settings_ui.rs#L520) |
| Saved findings by kind | Risultati salvati per tipo | [TSV:133](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L133) | [evidence_groups.rs:90](../../crates/engine/src/tools/evidence_groups.rs#L90) |
| No saved findings yet | Ancora nessun risultato salvato | [TSV:134](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L134) | [workbench.rs:328](../../crates/ui-egui/src/workbench.rs#L328) |
| What tools find is saved here; nothing runs again to show it. | Qui vengono salvati i risultati dei tool; mostrarli non esegue di nuovo alcuna operazione. | [TSV:135](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L135) | [workbench.rs:328](../../crates/ui-egui/src/workbench.rs#L328) |
| Ask about this | Chiedi informazioni su questo | [TSV:136](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L136) | [game_files.rs:91](../../crates/ui-egui/src/game_files.rs#L91) · [lib.rs:1755](../../crates/ui-egui/src/lib.rs#L1755) · [state.rs:463](../../crates/ui-egui/src/state.rs#L463) |
| Attached: {what} | Allegato: {what} | [TSV:137](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L137) | [evidence_groups.rs:156](../../crates/engine/src/tools/evidence_groups.rs#L156) · [chat.rs:389](../../crates/ui-egui/src/chat.rs#L389) · [lib.rs:1758](../../crates/ui-egui/src/lib.rs#L1758) |
| Remove the attachment | Rimuovi l’allegato | [TSV:138](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L138) | [chat.rs:391](../../crates/ui-egui/src/chat.rs#L391) |
| Extracted by | Estratto da | [TSV:139](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L139) | [make.rs:293](../../crates/ui-egui/src/make.rs#L293) |
| No separate AI | Nessuna AI separata | [TSV:140](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L140) | [make.rs:311](../../crates/ui-egui/src/make.rs#L311) |
| The builder takes what it needs itself. | Il builder recupera autonomamente ciò che gli serve. | [TSV:141](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L141) | [make.rs:327](../../crates/ui-egui/src/make.rs#L327) |
| After the study, this AI takes the game's own files out for the builder. For everything you make, like Extracts in Settings → AI. | Dopo lo studio, questa AI estrae i file del gioco per il builder. Vale per tutto ciò che crei, come Estratti in Impostazioni → AI. | [TSV:142](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L142) | [make.rs:340](../../crates/ui-egui/src/make.rs#L340) |
| unknown version | versione sconosciuta | [TSV:143](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L143) | [format_tools.rs:169](../../crates/engine/src/tools/format_tools.rs#L169) · [engine_ui.rs:428](../../crates/ui-egui/src/engine_ui.rs#L428) |
| the folder set in Settings → Engines | la cartella impostata in Impostazioni → Engine | [TSV:144](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L144) | [engine_ui.rs:422](../../crates/ui-egui/src/engine_ui.rs#L422) |
| the engine store | il deposito degli engine | [TSV:145](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L145) | [session.rs:123](../../crates/engine/src/session.rs#L123) · [settings.rs:372](../../crates/engine/src/settings.rs#L372) · [tool.rs:249](../../crates/engine/src/tool.rs#L249) |
| a standard install folder | una cartella di installazione standard | [TSV:146](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L146) | [engine_ui.rs:424](../../crates/ui-egui/src/engine_ui.rs#L424) |
| an unpacked copy | una copia estratta | [TSV:147](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L147) | [engine_ui.rs:425](../../crates/ui-egui/src/engine_ui.rs#L425) |
| Ghidra {version}: {path}, from {source}. | Ghidra {version}: {path}, da {source}. | [TSV:148](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L148) | [engine_ui.rs:429](../../crates/ui-egui/src/engine_ui.rs#L429) |
| Raw agent stream | Flusso Raw degli agent | [TSV:149](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L149) | [settings_ui.rs:388](../../crates/ui-egui/src/settings_ui.rs#L388) |
| Adds a Raw tab to the Advanced console: everything each AI is sent and sends back, as it happens, with secrets hidden. It's kept in memory on this computer and never sent anywhere. | Aggiunge una scheda Raw alla console Avanzata: tutto ciò che ogni AI riceve e restituisce, in tempo reale e con i segreti nascosti. I dati restano nella memoria di questo computer e non vengono inviati altrove. | [TSV:150](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L150) | [settings_ui.rs:389](../../crates/ui-egui/src/settings_ui.rs#L389) |
| Accessibility floor | Requisiti minimi di accessibilità | [TSV:151](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L151) | [settings_ui.rs:1494](../../crates/ui-egui/src/settings_ui.rs#L1494) |
| Websites: every page must give its controls a name, its pictures an alt attribute and say its language, even where the original doesn't. A floor, not an accessibility audit. | Siti web: ogni pagina deve assegnare un nome accessibile ai controlli, un attributo alt alle immagini e dichiarare la propria lingua, anche quando l’originale non lo fa. È un livello minimo, non una verifica completa dell’accessibilità. | [TSV:152](../../crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv#L152) | [settings_ui.rs:1495](../../crates/ui-egui/src/settings_ui.rs#L1495) |

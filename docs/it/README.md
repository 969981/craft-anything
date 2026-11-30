# Documentazione italiana di Craft Anything

[README italiano](../../README.it.md) · [Documentazione originale](../localization.md)

Queste guide traducono la documentazione del progetto alla revisione `eef22259`.
Comandi, flag, id dei tool, nomi dei file, campi di configurazione e termini tecnici restano
in inglese. Le verifiche storiche indicate nelle guide sono quelle delle fonti: la traduzione
non equivale a una nuova prova con account, dispositivi o provider reali.
Le traduzioni sono assistite da AI; la revisione linguistica da parte di un madrelingua è pendente.

## Guide disponibili

| Guida | Contenuto |
|---|---|
| [Avvio, download e panoramica](../../README.it.md) | Installazione, modalità, workflow e pacchetti del progetto. |
| [Claude Code](claude-code.md) | Builder, MCP, approvazioni, Clean room, Flatpak e questioni aperte sui termini. |
| [Codex](codex.md) | Rilevamento, autenticazione, configurazione MCP, approvazioni e ripresa delle sessioni. |
| [GitHub Copilot](copilot.md) | ACP, modelli, ragionamento, contesto, tool consentiti, risultati e limiti verificati. |
| [Grok Build](grok.md) | Build Deep, accesso separato, modelli e restrizioni di chat e Clean room. |
| [OpenCode](opencode.md) | Versione V2, esecuzione locale e SSH, modelli, permessi e sessioni incomplete. |
| [Catalogo dei tool](tools.md) | I 311 tool dell’engine, con id invariati ed etichette italiane. |
| [Id dei tool](tool-ids.md) | Nomi stabili per MCP, CLI, agent e codice Rust. |
| [Licenze](licences.md) | Policy sulle dipendenze e generazione delle licenze di terzi. |

## Stato della localizzazione dell'interfaccia

In **Settings → General → Language** scegli **Italiano**. Le normali azioni sono in italiano,
con registro informale; i termini **Clean room**, **Deep**, **AI**, **build**, **builder**,
**engine**, **tool**, **coding agent**, **provider**, **target**, **workbench** e **runtime**
restano in inglese.

Il catalogo principale contiene 1.539 chiavi e conserva placeholder ed escape dell'originale.
Le 148 proposte in `crates/ui-egui/src/i18n/it/r2.9-awaiting-draft.tsv` sono tutte commentate:
**non vengono mostrate dall'app**. Comprendono 144 stringhe già elencate in `i18n/awaiting.txt`
e quattro titoli/descrizioni di Settings non rilevati dall'attuale scanner di copertura.
Attivarle richiede un aggiornamento coordinato, perché il test esistente impone lo stesso
insieme di chiavi nei 14 cataloghi principali. Il test non è stato indebolito e le altre lingue
non sono state riempite con traduzioni inglesi fittizie.

Le risposte AI, i testi dell'utente, le prove, i risultati grezzi e i report conservano la propria
lingua. CLI, MCP e dati salvati non diventano italiani cambiando la lingua dell'interfaccia.

## Riferimenti tecnici ancora in inglese

Le pagine seguenti rimangono i riferimenti originali e non sono tradotte da questo pacchetto:

- [Stato delle verifiche dei tool](../tool-status.md).
- [Formati dei dati](../file-formats.md), [estensioni](../extending.md),
  [design system](../design-system.md) e [release](../releasing.md).
- [Regole di localizzazione](../localization.md), [pitfalls](../pitfalls.md),
  [stato del progetto](../STATUS.md), [roadmap](../ROADMAP.md) e [storico](../roadmap-history.md).

Le guide inglesi possono essere aggiornate dopo la revisione indicata: confrontale prima di
usare opzioni introdotte più recentemente o di modificare l'integrazione.

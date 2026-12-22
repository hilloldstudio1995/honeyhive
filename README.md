<h1 align="center">Honeyhive - LLM Tracing and Prompt Evaluation for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-3fb950?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-166534?style=flat" alt="Version 2026"></p>

<p align="center"><i>Honeyhive, LLM observability, prompt evaluation, agent tracing, Windows desktop</i></p>

<p align="center"><img src="./assets/cover.png" alt="Honeyhive on Windows, reference page banner" width="100%"></p>

<h2 align="center">🪟 Get It for Windows 10/11</h2>

<p align="center">
  <a href="https://hilloldstudio1995.github.io/honeyhive/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A backend engineer at a small support-automation startup, two years on Honeyhive, spends most days tracing agent runs, scoring prompt replies against gold sets, and shipping fixes before customers notice.

## Opening question

> Q: What does a normal day look like in Honeyhive?

I open the trace explorer first thing, filtered to yesterday's failed or low-scoring sessions, and read the spans. Most mornings it's one bad tool call or a prompt drift, and Honeyhive already shows the exact input, output and latency for each step, so I fix it without guessing.
​
## On the workflow

> Q: How do you start a new project or dataset?

I create a dataset first and upload a few dozen real production inputs as gold rows. Then I run my prompt against them with an evaluator, so from the first session I get a score baseline instead of vibes. Naming the dataset for the use case, not the model, saves pain later.

> Q: What does the middle of a session look like?
​
I stay in the session view and step through spans with the timeline, checking where the agent wandered. When a prompt change is ready, I run it side by side against the baseline in the comparison view and watch the score delta before touching production.

> Q: How do you wrap up and hand things off?

I annotate the interesting traces, flag the ones that still fail, and export the dataset as JSONL so the team can rerun it after the next model bump. The eval report and the annotated traces together make a short, readable handoff note.

## Hot takes

| Topic | Hot take |
| --- | --- |
| Sampling | trace everything in dev, sample in prod |
| Scores | one evaluator beats five vague ones |
| Annotations | worth doing from week one |
| Dashboards | overrated next to the trace itself |
| Prompt versioning | best kept simple, one branch per experiment |

## Closing question
​
> Q: What would you tell someone starting with Honeyhive today?

Create a small gold dataset on day one and score every prompt change against it, even before you trust the evaluator. That habit turns later debugging sessions into a quick check instead of arguing about whether the output looks better.

## Notes

Honeyhive is a product of its respective vendor. This page is an independent write-up, not affiliated with or endorsed by Honeyhive. Names and features belong to their owners, and version differences are worth checking.

<!-- m:faa8b711b9 -->

<h1 align="center">Copilot Instructions - Reusable AI Coding Standards on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-4c9a2a?style=flat&labelColor=1f2328" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-f59e0b?style=flat&labelColor=1f2328" alt="Version 2026.1"></p>

<p align="center"><i>Copilot Instructions, custom instruction files, coding standards templates, Windows setup guide, Copilot configuration</i></p>

<p align="center"><img src="./assets/cover.png" alt="Copilot Instructions on Windows, reference page banner" width="100%"></p>

<h2 align="center">📀 Windows 10/11 Setup Guide</h2>

<p align="center">
  <a href="https://newshellowl9899.github.io/copilot-instructions/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user
​
A freelance .NET developer with twelve years on Windows, who has been using Copilot Instructions for about a year on client projects ranging from WinForms line-of-business tools to ASP.NET Core APIs.

## Opening question
​
> Q: What does Copilot Instructions look like in your average working day?

Most days it is the first thing I open. I drop the repository's template files into a new solution's `.github` folder, tweak the coding standards to match the client's existing codebase, and then Copilot actually writes things that look like our code instead of a tutorial.

## On the workflow

> Q: How do you start a new project in Copilot Instructions?

Clone the template set, copy `.github/copilot-instructions.md` into the new repo, and edit it before writing a single line. The Windows setup guide is what I follow to wire the path into VS Code and Visual Studio. Ten minutes now saves a week of re-teaching Copilot the project's conventions later.

> Q: What happens in the middle of a working session?

I keep the instruction file open alongside the solution and edit it live. When Copilot keeps suggesting the wrong exception pattern or ignores our naming convention, I add a line to the instructions and the next suggestion changes. It is a feedback loop, not a one-time config.

> Q: How do you finish or hand off a project?

Before delivery I prune the instruction file down to the rules that survived the project, then commit it to the repo's `.github` folder. Clients get it along with the code. Their devs inherit the same Copilot behaviour, which is the part they never expected to be useful.

## Hot takes

| Topic | Hot take |
| --- | --- |
| Instruction length | Shorter beats thorough every single time |
| Templates | Worth reading fully before copying |
| Keyword matching | Overrated, context matters more |
| Version control | Commit the instruction file early |
| Windows setup | Follow the guide once, then forget it |

## Closing question

> Q: What would you tell someone starting with Copilot Instructions today?

Write your own instruction file before you copy a community template. Start with five rules that come from actual code review comments on your last project. The templates are good reference, but your own conventions are what make the suggestions land. Add to it weekly and trim it monthly.

## Notes
​
Copilot Instructions is a community repository and is not affiliated with or endorsed by GitHub, Microsoft, or Visual Studio. Copilot, GitHub, and Visual Studio are trademarks of their respective owners. Template contents reflect contributor practice only.

<!-- m:3ffc4ce66c -->


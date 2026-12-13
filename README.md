<h1 align="center">Sqlwave 12 - SQL Database Management and Query Tool on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2b8a3e?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1668b0?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-ea580c?style=flat" alt="Release v1.0"></p>

<p align="center"><i>Sqlwave 12 - SQL query builder, schema comparison, batch script execution</i></p>

<p align="center"><img src="./assets/cover.png" alt="Sqlwave 12 on Windows, reference page banner" width="100%"></p>
​
<h2 align="center">📥 Get Started on Windows</h2>

<p align="center">
  <a href="https://lopezgalina21.github.io/sqlwave-12/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## In 60 seconds

* Sqlwave 12 is a SQL database management and query tool with a visual query builder.
* On day one you connect a database, build a query visually, and run a batch script.
* After you press Go, results appear in a grid you can sort, filter, and export.
​
## First 3 clicks
​
1. Click File > Connect and fill in your server name, database, and login.
2. Click Query > Visual Builder, drag tables onto the canvas, and check the join boxes.
3. Press F5 to run the generated SQL and view rows in the results grid.

## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| Ctrl+N | New query tab |
| Ctrl+S | Save current script |
| Ctrl+O | Open a SQL file |
| F5 | Execute the full script |
| Ctrl+Enter | Execute selected statement |
| Ctrl+Shift+B | Open the visual query builder |
| Ctrl+D | Compare two schemas |
| F9 | Run batch script on selected targets |
| Ctrl+Shift+E | Export results to CSV |
| Ctrl+F | Find text in the current editor |

## Next steps

* **Customize the output folder** - Point exports and batch logs at a project folder you check into source control.
* **Set up a second profile** - Save a separate connection profile per environment so dev and staging stay apart.
* **Schedule a schema comparison** - Compare production against staging weekly and review the diff report before changes.
​
## FAQ

### How does the visual query builder turn my drags into SQL?

Each table and join you place on the canvas updates a live SQL pane, so you can copy the statement or run it directly with F5.

### Can I run one batch script against several databases at once?

Yes. Select multiple targets in the connection tree, press F9, and Sqlwave 12 executes the script on each one and logs per-target results.

### Does schema comparison show me what will change before I apply it?

The compare view lists added, dropped, and altered objects side by side, and nothing is applied until you confirm the generated change script.

## Notes

Sqlwave is a product of its respective vendor. Windows is a trademark of Microsoft Corporation. All other trademarks belong to their owners.

<!-- m:f30333deb4 -->


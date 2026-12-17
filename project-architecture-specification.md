# Project Specification: Personal Life Management System (Rust)

## 1. Vision & Purpose

This project is a local-first, single-binary personal life management application written in Rust. Its primary dual purpose is to serve as a comprehensive daily utility for tracking personal metrics and to act as a structured, real-world vehicle for mastering intermediate-to-advanced Rust concepts beyond introductory tutorials.

The system will feature a dual-interface architecture: a fast, scriptable Command-Line Interface (CLI) for rapid data entry and ingestion, and a rich Graphical User Interface (GUI) anchored by a central calendar view that aggregates activity across all life domains.

---

## 2. Core Architectural Principles

* **Workspace Separation:** The codebase will be structured as a Cargo Workspace, decoupling the core business logic and database layer from the presentation layers (CLI and GUI).
* **Local-First & Portable:** All data lives locally in a single SQLite database file. Portability across machines is achieved via clean database export/import mechanisms (e.g., SQLite backup APIs, encrypted archives, or JSON/SQL dumps).
* **AI-Assisted Ingestion:** Arbitrary external spreadsheets (`.csv`, `.xlsx`) are normalized into strict internal Rust data structures using the Gemini API (leveraging Structured Outputs / JSON schemas), eliminating the need to write brittle, custom parsers for every spreadsheet variation.
* **Incremental Vertical Slices:** Each domain module (Finance, Books, Movies, Workouts, Journal) will be built end-to-end in the CLI first, stabilized in the core library, and subsequently exposed as a tab in the GUI.

---

## 3. System Architecture & Tech Stack

### Cargo Workspace Structure

```text
life-manager/
├── Cargo.toml              # Workspace manifest
├── crates/
│   ├── core/               # Domain models, validation, error types
│   ├── storage/            # SQLite persistence layer, migrations, import/export
│   ├── cli/                # Binary crate for terminal interaction (clap)
│   └── gui/                # Binary crate for desktop interface (egui or iced)
```

### Recommended Rust Crate Ecosystem

* **Database:** `rusqlite` (with `bundled` SQLite for zero system-dependency friction) to store all domain records locally.
* **CLI Framework:** `clap` (derive API for type-safe argument parsing).
* **Async Runtime & HTTP:** `tokio` and `reqwest` (for communicating with the Gemini REST API).
* **Serialization:** `serde` and `serde_json` (crucial for mapping Gemini JSON responses into strongly-typed Rust structs).
* **Exact Decimal & Dates:** `rust_decimal` (avoiding floating-point drift in account balances) and `chrono` (`NaiveDate`).
* **Spreadsheet Parsing:** `csv` (for CSVs) and `calamine` (for reading `.xlsx` files into raw text/rows before sending to Gemini).
* **GUI Framework:** `eframe` / `egui` (immediate mode, pure Rust, very fast to iterate on dashboards and calendars) or `iced` (Elm-inspired reactive architecture).
* **Error Handling:** `thiserror` (for structured library errors in `core` and `storage`) and `anyhow` (for ergonomic application-level error reporting in `cli` and `gui`).

---

## 4. Functional Modules & Data Models

Based on your provided sample files, the system will manage five core domains, all linked by date to the central calendar:

### A. Personal Finance — Net Worth & Account Snapshots (Phase 1 Target)

* **Source Data Inspiration:** `Finance_2.xlsx` (Tracking cash, investment, and retirement accounts and their periodic balances over months and years).
* **Core Entities:**
  * `Account` (`id`, `name`, `kind`: *Cash / Investment / Retirement / Debt*, `institution`, `notes`, `is_active`).
  * `BalanceSnapshot` (`id`, `account_id`, `date`, `balance` as exact `Decimal`, `notes`).
* **AI Features:** Parsing multi-sheet/monthly `Finance_2.xlsx` layouts into normalized `Account` and `BalanceSnapshot` records, summarizing net worth trends, highlighting month-over-month or year-over-year allocation shifts (e.g., cash vs. retirement vs. brokerage).

### B. Books Read

* **Source Data Inspiration:** `goodreads_library_export.csv` (Title, Author, ISBN, My Rating, Average Rating, Pages, Date Read, Exclusive Shelf, My Review).
* **Core Entities:** `Book` (metadata, status: *To-Read / Reading / Read*, rating, page count, start/finish dates, notes/review).
* **AI Features:** Generating thematic tags, summarizing takeaways from user notes, and recommending next reads based on high-rated history.

### C. Movies Watched

* **Source Data Inspiration:** `Movie Monday.xlsx` (Title, Watch Date, Attendees/Social context, Ratings, Notes).
* **Core Entities:** `Movie` (title, release year, watch date, rating, tags/companions, review).
* **AI Features:** Enriching sparse spreadsheet entries (e.g., fetching director, genre, runtime, and synopsis from just a movie title and watch date).

### D. Gym & Workouts

* **Source Data Inspiration:** `5-3-1 Calculator.xlsx` (Training Maxes, Cycle/Week progressions, Main Lifts: Squat, Bench, Deadlift, OHP, calculated set/rep schemes).
* **Core Entities:** `WorkoutSession` (date, cycle/week metadata, notes), `ExerciseSet` (exercise name, weight, reps, RPE, is_warmup).
* **AI Features:** Parsing custom lifting logs, calculating estimated 1RMs, and suggesting accessory movements or deload adjustments.

### E. Daily Journal

* **Core Entities:** `JournalEntry` (date, markdown content, mood score, linked tags).
* **AI Features:** Sentiment analysis, extracting action items, and generating weekly/monthly reflection summaries correlated with workout and net worth habits.

---

## 5. Data Ingestion & Portability Pipeline

### The Gemini Ingestion Pipeline

1. **Raw Extraction:** The user passes a `.csv` or `.xlsx` file via CLI (`life import finance ./Finance_2.xlsx`). `calamine` or `csv` extracts the raw sheets/rows into a lightweight intermediate representation (e.g., CSV string chunks).
2. **Schema-Enforced Prompting:** `core` / `storage` sends the raw text chunk to the Gemini API (`gemini-2.5-flash`) with a strict `response_schema` matching the target Rust struct (e.g., `Vec<BalanceSnapshot>` paired with account names/types).
3. **Validation & Staging:** Rust deserializes the JSON response via `serde`. Invalid rows are flagged; valid rows are presented in a CLI preview table for user confirmation before committing to SQLite.

### Cross-Computer Portability

* **Export:** `life db export --output backup_2026_12_17.db` uses SQLite's online backup API (`rusqlite::backup`) to create a safe, atomic snapshot of the database even while the app is running.
* **Import:** `life db import ./backup_2026_12_17.db` verifies schema version compatibility via migrations before replacing or merging records.
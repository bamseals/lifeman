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
│   ├── core/               # Domain models, SQLite layer, Gemini client, import/export
│   ├── cli/                # Binary crate for terminal interaction (clap)
│   └── gui/                # Binary crate for desktop interface (egui or iced)
```

### Recommended Rust Crate Ecosystem

* **Database:** `sqlx` (compile-time checked SQL queries, async support, built-in migrations) or `rusqlite` (synchronous, zero-runtime overhead, great for learning ownership/lifetimes). *Note: `rusqlite` is often ideal for local desktop apps to avoid async complexity early on, or `sqlx` with `tokio` if async HTTP calls to Gemini are handled concurrently.*
* **CLI Framework:** `clap` (derive API for type-safe argument parsing).
* **Async Runtime & HTTP:** `tokio` and `reqwest` (for communicating with the Gemini REST API).
* **Serialization:** `serde` and `serde_json` (crucial for mapping Gemini JSON responses into strongly-typed Rust structs).
* **Spreadsheet Parsing:** `csv` (for CSVs) and `calamine` (for reading `.xlsx` files into raw text/rows before sending to Gemini).
* **GUI Framework:** `eframe` / `egui` (immediate mode, pure Rust, very fast to iterate on dashboards and calendars) or `iced` (Elm-inspired reactive architecture).
* **Error Handling:** `thiserror` (for structured library errors in `core`) and `anyhow` (for ergonomic application-level error reporting in `cli` and `gui`).

---

## 4. Functional Modules & Data Models

Based on your provided sample files, the system will manage five core domains, all linked by date to the central calendar:

### A. Personal Finance (Phase 1 Target)

* **Source Data Inspiration:** `Finance.xlsx` (Monthly tabs, itemized expenses, categories, income vs. outflow, and long-term budget/savings goals).
* **Core Entities:** `Transaction` (date, amount in cents/integer to avoid floating-point errors, category, merchant/description, account, type), `BudgetCategory`, `Account`.
* **AI Features:** Categorizing raw bank/spreadsheet rows, summarizing monthly spending anomalies, and mapping arbitrary `.xlsx` columns to the `Transaction` schema.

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
* **AI Features:** Sentiment analysis, extracting action items, and generating weekly/monthly reflection summaries correlated with workout and spending habits.

---

## 5. Data Ingestion & Portability Pipeline

### The Gemini Ingestion Pipeline

1. **Raw Extraction:** The user passes a `.csv` or `.xlsx` file via CLI (`life import finance ./Finance.xlsx`). `calamine` or `csv` extracts the raw sheets/rows into a lightweight intermediate representation (e.g., CSV string chunks).
2. **Schema-Enforced Prompting:** `core` sends the raw text chunk to the Gemini API (`gemini-2.5-flash`) with a strict `response_schema` matching the target Rust struct (e.g., `Vec<Transaction>`).
3. **Validation & Staging:** Rust deserializes the JSON response via `serde`. Invalid rows are flagged; valid rows are presented in a CLI preview table for user confirmation before committing to SQLite.

### Cross-Computer Portability

* **Export:** `life db export --output backup_2026_12_16.db` uses SQLite's online backup API (`rusqlite::backup`) to create a safe, atomic snapshot of the database even while the app is running.
* **Import:** `life db import ./backup_2026_12_16.db` verifies schema version compatibility via migrations before replacing or merging records.
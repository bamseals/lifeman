# Development Roadmap & Rust Learning Checklist

This is a living document designed to build your life manager incrementally while systematically introducing core Rust concepts. Check off items as you complete them.

---

## Phase 0: Workspace Setup & Rust Foundations

*Rust Concepts: Cargo Workspaces, Module Visibility (`pub`, `pub(crate)`), Error Handling (`thiserror` vs `anyhow`).*

* \[ \] Initialize a new Git repository and create a Cargo workspace (`Cargo.toml` with `members = ["crates/core", "crates/cli", "crates/gui"]`).
* \[ \] Configure `crates/core` as a library crate (`lib.rs`) and `crates/cli` as a binary crate (`main.rs`) that depends on `core`.
* \[ \] Set up structured error types in `core` using `thiserror` (e.g., `AppError::Database`, `AppError::Import`, `AppError::Api`).
* \[ \] Set up `clap` in `crates/cli` with a basic `--help` menu and subcommand skeleton (`finance`, `db`, `import`).

---

## Phase 1: Personal Finance (CLI) & SQLite Storage

*Rust Concepts: Structs, Enums, Ownership & Borrowing, Lifetimes, Traits (`From`, `TryFrom`), `Result`/`Option` combinators.*

* \[ \] **Domain Modeling:** Define `Transaction`, `TransactionType` (Income, Expense, Transfer), and `Category` structs in `core`. Represent money as `i64` (cents) rather than `f64` to prevent floating-point rounding bugs.
* \[ \] **Database Setup:** Integrate `rusqlite` (or `sqlx`) in `core`. Write a database initialization function that creates the `transactions` table if it doesn't exist.
* \[ \] **Repository Pattern:** Implement CRUD functions (`add_transaction`, `list_transactions`, `get_monthly_summary`) taking a database connection reference (`&Connection`).
* \[ \] **CLI Finance Commands:** Wire up `life finance add`, `life finance list --month 2026-12`, and `life finance summary` in `crates/cli`.
* \[ \] **Portability (Save/Load):** Implement `life db export <path>` and `life db import <path>` using SQLite's backup API so you can safely move your database file between machines.

---

## Phase 2: Gemini API Integration & Smart Spreadsheet Import

*Rust Concepts: Async/Await (`tokio`), Serialization (`serde`), Generics & Trait Bounds, HTTP Requests (`reqwest`), Environment Variables (`dotenvy`).*

* \[ \] **API Client:** Create a `GeminiClient` struct in `core` using `reqwest` to send POST requests to the Gemini API, reading your API key from an environment variable (`GEMINI_API_KEY`).
* \[ \] **Structured Outputs:** Define a `serde::Deserialize` struct for expected Gemini responses and pass a JSON schema in the API payload so Gemini guarantees valid JSON output.
* \[ \] **Spreadsheet Reader:** Add `calamine` and `csv` to `core`. Write a generic reader function that extracts rows from `Finance.xlsx` or `.csv` files into raw text chunks.
* \[ \] **AI Normalization Pipeline:** Build `life import finance <file_path>`. Send raw spreadsheet rows to Gemini to map messy columns into clean `Transaction` structs.
* \[ \] **Interactive CLI Confirmation:** Display the parsed transactions in the terminal (using a crate like `comfy-table`) and prompt `[y/N]` before inserting them into SQLite.

---

## Phase 3: GUI Foundation & The Central Calendar

*Rust Concepts: State Management, Closures, Smart Pointers (`Arc`, `Mutex` if sharing state across threads), Architecture decoupling.*

* \[ \] **GUI Crate Setup:** Add `eframe` / `egui` (or `iced`) to `crates/gui` and link it to `crates/core`.
* \[ \] **Application State:** Design the main `LifeApp` struct holding a connection to `core`, current active tab, and selected date.
* \[ \] **Main Calendar View:** Build a monthly calendar grid widget on the primary tab. Query `core` for all transactions occurring in the visible month and render daily totals/indicators on each calendar cell.
* \[ \] **Finance Tab:** Create a dedicated Finance tab displaying transaction tables, category breakdowns, and an interface to trigger file imports visually.
* \[ \] **Background Tasks:** Ensure Gemini API calls in the GUI run on a background thread/task (`std::thread` or `tokio::spawn`) so the UI never freezes during spreadsheet imports.

---

## Phase 4: Expanding Domains (Books, Movies, Workouts, Journal)

*Rust Concepts: Traits for shared behavior (e.g., a `CalendarEvent` trait implemented by every domain model), Database Migrations.*

* \[ \] **Books Module:**
  * \[ \] Add `books` SQLite table and migration.
  * \[ \] Build CLI commands & Gemini importer tailored to `goodreads_library_export.csv`.
  * \[ \] Add Books tab to GUI and surface "Date Read" events on the main Calendar.
* \[ \] **Movies Module:**
  * \[ \] Add `movies` SQLite table.
  * \[ \] Build CLI commands & Gemini importer for `Movie Monday.xlsx` (using Gemini to auto-fill genres, directors, and runtime).
  * \[ \] Add Movies tab to GUI and surface watch dates on the Calendar.
* \[ \] **Workouts Module (5/3/1):**
  * \[ \] Design relational tables (`workouts` and `sets`) to handle structured lifting data from `5-3-1 Calculator.xlsx`.
  * \[ \] Implement 5/3/1 percentage calculators and PR tracking in `core`.
  * \[ \] Add Workouts tab to GUI and log workout days on the Calendar.
* \[ \] **Journal Module:**
  * \[ \] Add `journal_entries` table supporting Markdown text.
  * \[ \] Add a daily journal editor pane directly alongside the Calendar view in the GUI, plus AI weekly reflection summaries.

---

## Phase 5: Polish & Advanced Rust Mastery

* \[ \] **Unit & Integration Testing:** Write unit tests in `core` using an in-memory SQLite database (`Connection::open_in_memory()`) to test importers and financial calculations without touching real files.
* \[ \] **Cross-Platform Packaging:** Configure release builds (`cargo build --release`) and test exporting/importing your `.db` file across your different computers.
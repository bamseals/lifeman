# Development Roadmap & Rust Learning Checklist

This is a living document designed to build your life manager incrementally while systematically introducing core Rust concepts. Check off items as you complete them.

---

## Phase 0: Workspace Setup & Rust Foundations

*Rust Concepts: Cargo Workspaces, Module Visibility (`pub`, `pub(crate)`), Error Handling (`thiserror`), `rust_decimal`, `chrono`, `rusqlite` basics.*

* \[x\] Initialize a Git repository and create a Cargo workspace (`Cargo.toml` with `members = ["crates/core", "crates/storage", "crates/cli"]`).
* \[x\] Configure `crates/core` and `crates/storage` as library crates and `crates/cli` as a binary crate.
* \[x\] Set up structured error types using `thiserror` (`CoreError`, `StorageError`).
* \[x\] Verify end-to-end SQLite round-tripping with a smoke test in `crates/cli`.
* \[ \] **Refactor Note:** Pivot `crates/core/src/finance.rs` and `crates/storage` from `Transaction`/`TransactionKind` to `Account`/`AccountKind` and `BalanceSnapshot` to match `Finance_2.xlsx`.

---

## Phase 1: Personal Finance — Accounts & Balances (CLI) & SQLite Storage

*Rust Concepts: Structs, Enums, Relational Foreign Keys, Ownership & Borrowing, `Result`/`Option` combinators, `clap` Derive API.*

* \[ \] **Domain Modeling:** Replace/update `crates/core/src/finance.rs` with:
  * `AccountKind` enum (`Cash`, `Investment`, `Retirement`, `Debt`).
  * `Account` struct (`id`, `name`, `kind`, `institution: Option<String>`, `is_active: bool`).
  * `BalanceSnapshot` struct (`id`, `account_id`, `date: NaiveDate`, `balance: Decimal`, `notes: Option<String>`).
* \[ \] **Database Schema:** Update `crates/storage` to create relational `accounts` and `balance_snapshots` tables (with a foreign key `account_id REFERENCES accounts(id)` and a uniqueness constraint on `(account_id, date)` if tracking one snapshot per account per date).
* \[ \] **Repository Methods:** Implement CRUD and query methods on `Database`:
  * `create_account`, `list_accounts`
  * `record_balance` (upsert balance for an account + date)
  * `list_balances_for_account`, `get_net_worth_by_date` (summing cash/investment/retirement minus debt)
* \[ \] **CLI Finance Commands (`clap`):** Wire up:
  * `life finance account add --name "..." --kind retirement`
  * `life finance account list`
  * `life finance balance set --account "..." --date 2026-12-01 --amount 12500.00`
  * `life finance summary` (current net worth + breakdown by `AccountKind`, month-over-month delta)
* \[ \] **Portability (Save/Load):** Implement `life db export <path>` and `life db import <path>` using SQLite's backup API so you can safely move your database file between machines.

---

## Phase 2: Gemini API Integration & Smart Spreadsheet Import

*Rust Concepts: Async/Await (`tokio`), Serialization (`serde`), Generics & Trait Bounds, HTTP Requests (`reqwest`), Environment Variables (`dotenvy`).*

* \[ \] **API Client:** Create a `GeminiClient` struct using `reqwest` to send POST requests to the Gemini API, reading your API key from an environment variable (`GEMINI_API_KEY`).
* \[ \] **Structured Outputs:** Define `serde::Deserialize` structs for expected Gemini responses and pass a JSON schema in the API payload so Gemini guarantees valid JSON output.
* \[ \] **Spreadsheet Reader:** Add `calamine` and `csv` to read raw sheets/rows from `Finance_2.xlsx` or `.csv` files into text chunks.
* \[ \] **AI Normalization Pipeline:** Build `life import finance <file_path>`. Send raw spreadsheet rows to Gemini to map accounts and historical monthly/yearly balances into clean `Account` and `BalanceSnapshot` structs.
* \[ \] **Interactive CLI Confirmation:** Display the parsed accounts and balance snapshots in the terminal (using a crate like `comfy-table`) and prompt `[y/N]` before inserting/upserting into SQLite.

---

## Phase 3: GUI Foundation & The Central Calendar

*Rust Concepts: State Management, Closures, Smart Pointers (`Arc`, `Mutex` if sharing state across threads), Architecture decoupling.*

* \[ \] **GUI Crate Setup:** Add `eframe` / `egui` (or `iced`) to `crates/gui` and link it to `crates/core` and `crates/storage`.
* \[ \] **Application State:** Design the main `LifeApp` struct holding a connection to `Database`, current active tab, and selected date.
* \[ \] **Main Calendar View:** Build a monthly calendar grid widget on the primary tab. Surface snapshot dates and net worth milestones alongside other life events.
* \[ \] **Finance Tab:** Create a dedicated Finance tab displaying:
  * Account list grouped by Cash / Investment / Retirement / Debt.
  * Net worth over time (line/bar chart of monthly/yearly snapshots).
  * Form to record new monthly balances and trigger spreadsheet imports visually.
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

* \[ \] **Unit & Integration Testing:** Write unit tests using an in-memory SQLite database (`Connection::open_in_memory()`) to test importers, net worth calculations, and schema constraints without touching real files.
* \[ \] **Cross-Platform Packaging:** Configure release builds (`cargo build --release`) and test exporting/importing your `.db` file across your different computers.
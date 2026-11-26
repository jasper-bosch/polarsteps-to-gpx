default:
    just --list

# Install the project as a binary in the cargo bin directory
install:
    cargo install --path .

################################################################################

# Build the project in release mode
[group('build')]
build:
    cargo build --release

# Clean the project
[group('build')]
clean:
    cargo clean

# Build the project in debug mode
[group('build')]
debug:
    cargo build

# Clean and then build the project in release mode
[group('build')]
rebuild: clean build

################################################################################

# Audit dependencies for security advisories (requires cargo-audit)
[group('check')]
audit:
    cargo audit

# Check the project for formatting, linting, and tests (requires cargo-machete and -outdated)
[group('check')]
check:
    cargo fmt -- --check
    cargo clippy --all-targets -- -D warnings
    cargo test
    cargo machete
    cargo outdated -R

# Run the checks that CI runs (requires cargo-machete)
[group('check')]
ci: format-check lint unused test

# Format the project
[group('check')]
format:
    cargo fmt

# Check formatting without changing any files
[group('check')]
format-check:
    cargo fmt --check

# Check for unused/outdated/unmaintained dependencies (requires cargo-machete, -outdated and -unmaintained)
[group('check')]
deps:
    cargo machete
    cargo outdated -R --exit-code 1
    cargo unmaintained

# Run clippy on the project and treat warnings as errors
[group('check')]
lint:
    cargo clippy --all-targets -- -D warnings

# Sweep the project with clippy's unstable nursery lints (advisory, not part of CI)
[group('check')]
lint-nursery:
    cargo clippy --all-targets -- -W clippy::nursery

# Check for unused dependencies (requires cargo-machete)
[group('check')]
unused:
    cargo machete

################################################################################

# Check the code coverage of the project and fail below 90% of lines (requires cargo-tarpaulin)
[group('dev')]
coverage:
    cargo tarpaulin --engine llvm --fail-under 90

# Generate and open the documentation
[group('dev')]
docs:
    cargo doc --open

# Automatically fix lint warnings
[group('dev')]
fix:
    cargo fix --allow-dirty

# Install development tools
[group('dev')]
init:
    cargo install --locked cargo-audit
    cargo install cargo-edit
    cargo install cargo-machete
    cargo install cargo-outdated
    cargo install --locked cargo-mutants
    cargo install --locked cargo-tarpaulin
    cargo install cargo-unmaintained

# Add --iterate to skip the mutants the previous run already caught or found unviable.
# Run mutation testing (requires cargo-mutants). Pass files to limit it, e.g. `just mutants --file src/lib.rs`
[group('dev')]
mutants *args:
    cargo mutants {{args}}

# A new file counts once it's `git add`ed.
# Run mutation testing on just the lines this branch changes from main, committed or not (requires cargo-mutants)
[group('dev')]
mutants-diff *args:
    mkdir -p target
    git diff $(git merge-base main HEAD) > target/mutants.diff
    cargo mutants --in-diff target/mutants.diff {{args}}

# Run the tests
[group('dev')]
test:
    cargo test

# Update dependencies within their semver ranges
[group('dev')]
update:
    cargo update

# Upgrade dependencies (requires cargo-edit)
[group('dev')]
upgrade:
    cargo upgrade

################################################################################

# Bump the major version (requires cargo-edit)
[group('version')]
bump-major:
    cargo set-version --bump major

# Bump the minor version (requires cargo-edit)
[group('version')]
bump-minor:
    cargo set-version --bump minor

# Bump the patch version (requires cargo-edit)
[group('version')]
bump-patch:
    cargo set-version --bump patch

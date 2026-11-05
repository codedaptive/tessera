# Tessera Makefile (2026-10-30): the targets codeteam's zone.mk calls and the ones the agents use.
# codeteam's launch script sets MAKEFILES=<codeteam>/zone/zone.mk, so zone-test, zone-test-one, zone-test-status
# and warm come from there; zone-test-one runs `make test-one DIR=...` below through zone-tool (record, cache, slots).
CARGO ?= cargo
.PHONY: test-one check fmt fmt-one lines bin

# DIR=src/<a>/<b> runs the unit tests in module a::b; DIR=tests/<lane> runs that integration test target.
# CARGO_TEST_ARGS: a bare name (CARGO_TEST_ARGS=program_name) is a test-name filter and replaces the module filter
# (cargo takes one positional filter); anything starting with a dash (--release -- --ignored --nocapture) is passed on
# after the module filter.
test-one:
	@test -n "$(DIR)" || { echo "test-one: set DIR"; exit 2; }
	@case "$(DIR)" in \
	  src/*) m=$$(echo "$(DIR)" | sed 's|^src/||; s|/$$||; s|/|::|g'); \
	    case "$(CARGO_TEST_ARGS)" in \
	      ""|-*) $(CARGO) test --lib "$$m::" $(CARGO_TEST_ARGS) ;; \
	      *) $(CARGO) test --lib $(CARGO_TEST_ARGS) ;; \
	    esac ;; \
	  tests/*) $(CARGO) test --test "$$(basename $(DIR))" $(CARGO_TEST_ARGS) ;; \
	  *) echo "test-one: DIR must start with src/ or tests/"; exit 2 ;; \
	esac

check:
	$(CARGO) check --all-targets

# The tessera binary at this checkout's tip, for the smoke run and the parity harness (TESSERA_BIN): cargo-target/debug/tessera.
bin:
	$(CARGO) build --bin tessera

# The whole crate. It follows src/lib.rs's #[path] lines into kernel/, which stays as upstream has it: lanes use fmt-one.
fmt:
	$(CARGO) fmt

# DIR=src/<module>... or tests/<lane>...: formats the .rs files under DIR only, so a lane formats inside its own walls
# (rustfmt follows a mod.rs into its child files, which sit under the same DIR). The crate root is refused: lib.rs
# reaches kernel/.
fmt-one:
	@case "$(DIR)" in \
	  src/?*|tests/?*) test -d "$(DIR)" || { echo "fmt-one: DIR must be a folder"; exit 2; }; \
	    find "$(DIR)" -name '*.rs' -exec rustfmt --edition 2021 {} + ;; \
	  *) echo "fmt-one: DIR must be a folder under src/ or tests/"; exit 2 ;; \
	esac

# Charter rule 3 as R-10 measures it (docs/RULINGS.md): every source file under DIR (test files left out) with more
# than LINES_LIMIT lines of code, as `<code> <formatted> <as written> <path>`. A line of code is a statement: comments
# and blank lines do not count, a wrapped statement counts once, statements packed onto one line count each
# (scripts/code_lines.py says how it counts). 150 is a rough ceiling: whether a file is one objective is the lane's and
# its reviewer's judgment. rustfmt reads stdin, so it neither follows mod lines nor writes a file. Prints nothing when
# every file is within the ceiling.
LINES_LIMIT ?= 150
lines:
	@test -n "$(DIR)" || { echo "lines: set DIR"; exit 2; }
	@find "$(DIR)" -name '*.rs' ! -name '*_tests.rs' | sort | xargs python3 "$(CURDIR)/scripts/code_lines.py" $(LINES_LIMIT)

# The whole crate, for the orchestrator's merge gate (make zone-test).
ZONE_TEST = $(CARGO) test

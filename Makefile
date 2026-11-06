# Tessera workspace targets called by codeteam's zone.mk and by agents.
# MAKEFILES=<codeteam>/zone/zone.mk supplies zone-test, zone-test-one, zone-test-status and warm.
# zone-test-one runs test-one below through zone-tool (record, cache, slots).
CARGO ?= cargo
.PHONY: test-one check fmt fmt-one lines bin

# DIR=crates/<crate> runs its library tests and its integration targets; /src/<a>/<b> runs library tests filtered to a::b::.
# DIR=crates/<crate>/tests runs every integration target; /tests/<target> selects one.
# A bare CARGO_TEST_ARGS name replaces the module filter; dash arguments are appended.
test-one:
	@test -n "$(DIR)" || { echo "test-one: set DIR"; exit 2; }
	@case "$(DIR)" in \
	  crates/*) d="$(DIR)"; d=$${d%/}; p=$${d#crates/}; p=$${p%%/*}; rest=$${d#crates/$$p}; \
	    case "$$rest" in \
	      "") $(CARGO) test -p "$$p" --lib --tests $(CARGO_TEST_ARGS) ;; \
	      /src/*) m=$$(echo "$${rest#/src/}" | sed 's|/|::|g'); \
	        case "$(CARGO_TEST_ARGS)" in \
	          ""|-*) $(CARGO) test -p "$$p" --lib "$$m::" $(CARGO_TEST_ARGS) ;; \
	          *) $(CARGO) test -p "$$p" --lib $(CARGO_TEST_ARGS) ;; \
	        esac ;; \
	      /tests) $(CARGO) test -p "$$p" --test '*' $(CARGO_TEST_ARGS) ;; \
	      /tests/*) $(CARGO) test -p "$$p" --test "$${rest##*/}" $(CARGO_TEST_ARGS) ;; \
	      *) echo "test-one: DIR must name a crate, source module, or integration target"; exit 2 ;; \
	    esac ;; \
	  *) echo "test-one: DIR must start with crates/"; exit 2 ;; \
	esac

check:
	$(CARGO) check --workspace --all-targets

# One shipped binary, built from this workspace's command crates.
bin:
	$(CARGO) build -p tessera --bin tessera

# Kernel mounts carry rustfmt::skip so the upstream subtree stays unchanged.
fmt:
	$(CARGO) fmt --all

# Format only Rust files under a crate folder; the kernel's mounted subtree is skipped.
fmt-one:
	@case "$(DIR)" in \
	  crates/?*) test -d "$(DIR)" || { echo "fmt-one: DIR must be a folder"; exit 2; }; \
	    find "$(DIR)" -name '*.rs' -exec rustfmt --edition 2021 {} + ;; \
	  *) echo "fmt-one: DIR must be a folder under crates/"; exit 2 ;; \
	esac

# Charter rule 3 as R-10 measures it: print over-limit production files under DIR.
# code_lines.py counts formatted statements; comments and blank lines do not count.
LINES_LIMIT ?= 150
lines:
	@case "$(DIR)" in crates/?*) ;; *) echo "lines: DIR must be under crates/"; exit 2 ;; esac
	@find "$(DIR)" -name '*.rs' ! -name '*_tests.rs' | sort | xargs python3 "$(CURDIR)/scripts/code_lines.py" $(LINES_LIMIT)

# The whole workspace, for the orchestrator's merge gate.
ZONE_TEST = $(CARGO) test --workspace

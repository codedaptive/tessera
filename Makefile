# Tessera workspace targets called by codeteam's zone.mk and by agents.
# MAKEFILES=<codeteam>/zone/zone.mk supplies zone-test, zone-test-one, zone-test-status and warm.
# zone-test-one runs test-one below through zone-tool (record, cache, slots).
CARGO ?= cargo
.PHONY: test-one test-group check fmt fmt-one lines bin bin-release windows-run

# Build and run the unit and integration tests on the Windows machine (gammaAI) at COMMIT (default develop), over
# ssh (MISSION "Done" item 10). A convenience run when that machine is free: never a gate, not in the build queue.
COMMIT ?= develop
windows-run:
	@sh "$(CURDIR)/scripts/windows_run.sh" "$(COMMIT)"

# Three kinds of test (D281): GROUP=unit (default), integration or validation; scripts/test_one.sh says what each runs.
# DIR=crates/<crate> runs the crate's tests in GROUP; /src/<a>/<b> runs unit tests filtered to a::b::.
# DIR=crates/<crate>/tests runs the integration targets (GROUP=validation: the validation target); /tests/<target> selects one.
# A bare CARGO_TEST_ARGS name replaces the module filter; dash arguments are appended.
GROUP ?= unit
test-one:
	@CARGO="$(CARGO)" CARGO_TEST_ARGS="$(CARGO_TEST_ARGS)" sh "$(CURDIR)/scripts/test_one.sh" "$(DIR)" "$(GROUP)"

# Every crate in GROUP, one after another; for the whole-workspace integration and validation runs.
test-group:
	@rc=0; for d in crates/*/; do [ -f "$$d/Cargo.toml" ] || continue; \
	  CARGO="$(CARGO)" CARGO_TEST_ARGS="$(CARGO_TEST_ARGS)" sh "$(CURDIR)/scripts/test_one.sh" "$${d%/}" "$(GROUP)" || rc=1; \
	done; exit $$rc

# The type-check zone-tool runs before a test (DIR comes through the environment, zone/docs/INTERFACE.md:359-371).
# No DIR, or DIR=.: the whole workspace. DIR=crates/<crate>[/...]: that crate with its targets, so a lead can check
# its own crates while another zone's caller still uses an old signature (Orc-Codeteam #11325). Any crates/<name>
# that does not exist is clean with nothing to check, a typo included: the recipe cannot tell a crate a lane owns but
# has not made yet from a wrong name, and zone-tool treats owned paths that match nothing as clean.
check:
	@d="$(DIR)"; case "$$d" in \
	  ""|.|./) $(CARGO) check --workspace --all-targets ;; \
	  crates/?*) c=$${d#crates/}; c=$${c%%/*}; \
	    test -e "crates/$$c" || { echo "check: crates/$$c does not exist; nothing to check"; exit 0; }; \
	    test -f "crates/$$c/Cargo.toml" || { echo "check: no crate at crates/$$c"; exit 2; }; \
	    $(CARGO) check -p "$$c" --all-targets ;; \
	  *) echo "check: DIR must be . or a path under crates/"; exit 2 ;; \
	esac

# One shipped binary, built from this workspace's command crates, under two names (S-171): `tessera`, and `ts` as a
# link to it in the same folder. The folder is cargo's own answer (`cargo metadata`), so a target dir set by
# CARGO_TARGET_DIR outside this recipe or by a config file is followed too.
TARGET_DIR_CMD = $(CARGO) metadata --format-version 1 --no-deps | python3 -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])'
bin:
	$(CARGO) build -p tessera --bin tessera
	ln -sf tessera "$$($(TARGET_DIR_CMD))/debug/ts"

# The same binary in the release profile (stripped, Cargo.toml [profile.release]), as parity's counted runs require.
bin-release:
	$(CARGO) build --release -p tessera --bin tessera
	ln -sf tessera "$$($(TARGET_DIR_CMD))/release/ts"

# Kernel mounts carry rustfmt::skip so the kernel subtree stays as taken. No --all: it also formats path
# dependencies, and the kernel-grammars pin is one and stays read-only (R-20). The root is a virtual workspace, so
# plain `cargo fmt` formats every member.
fmt:
	$(CARGO) fmt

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

# The whole workspace in GROUP, for the merge gate (zone.mk runs it as sh -c '...', so no single quotes here).
# unit is one cargo call over every library; integration and validation go crate by crate through test-group.
ifeq ($(GROUP),unit)
ZONE_TEST = $(CARGO) test --workspace --lib -- --skip integration::
else
ZONE_TEST = $(MAKE) --no-print-directory test-group GROUP=$(GROUP)
endif

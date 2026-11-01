# Tessera Makefile (2026-10-30): the targets codeteam's zone.mk calls and the ones the agents use.
# codeteam's launch script sets MAKEFILES=<codeteam>/zone/zone.mk, so zone-test, zone-test-one, zone-test-status
# and warm come from there; zone-test-one runs `make test-one DIR=...` below through zone-tool (record, cache, slots).
CARGO ?= cargo
.PHONY: test-one check fmt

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

fmt:
	$(CARGO) fmt

# The whole crate, for the orchestrator's merge gate (make zone-test).
ZONE_TEST = $(CARGO) test

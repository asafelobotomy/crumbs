#!/bin/sh
# A stand-in for the crumbs program in the window's smoke test: answers each read with the
# Settings page's test fixture (tests/uq/fixtures), and records every call in $FAKE_CRUMBS_LOG.
# A change (`clean`, `restore`, …) answers with clean-ok.json. Never touches a file.
fixtures=${FAKE_CRUMBS_FIXTURES:?}
[ -z "${FAKE_CRUMBS_LOG:-}" ] || printf '%s\n' "$*" >> "$FAKE_CRUMBS_LOG"
[ -z "${FAKE_CRUMBS_SLEEP:-}" ] || sleep "$FAKE_CRUMBS_SLEEP"
case "$*" in
    "scan --json") f=scan ;;
    "scan --switched-off --json") f=scan ;;
    "scan --system --json") f=scan-system ;;
    "drives --json") f=drives ;;
    "advice --json") f=advice ;;
    big\ --min*) f=big ;;
    map\ --json*) f=map ;;
    "dupes --limit 100 --json") f=dupes ;;
    "orphans --json") f=orphans ;;
    "history --limit 20 --json") f=history ;;
    "apps list --sort size --json") f=apps ;;
    "config show --json") f=config ;;
    "upkeep --status --json") f=upkeep ;;
    "watch --status --json") printf '{"schema_version":1,"data":{"enabled":false},"errors":[]}\n'; exit 0 ;;
    uninstall\ *--dry-run*) f=uninstall-preview ;;
    clean\ *|restore\ *|orphans\ --clean*|big\ --yes*|dupes\ --yes*|dupes\ --share-all*) f=clean-ok ;;
    *) printf '{"schema_version":1,"data":null,"errors":[{"source":"cli","message":"the fake crumbs has no answer for: %s"}]}\n' "$*"; exit 2 ;;
esac
cat "$fixtures/$f.json"

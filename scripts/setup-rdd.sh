#!/bin/sh
# Installs or upgrades RDD in the current directory. Run it again to upgrade.
set -eu

metamodel=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd -P)
templates=$metamodel/templates/rdd
target=$(pwd -P)

# Belong to RDD and are replaced on upgrade. A changed copy is kept as *.rdd-old.
managed='
.rdd/MODEL.md
.rdd/WORKFLOW.md
.rdd/check.sh
.rdd/templates/goal.md
.rdd/templates/requirement.md
.rdd/templates/adr.md
.claude/skills/rdd-semantic-check/SKILL.md
.github/workflows/rdd.yml
'
# Belong to the project. RDD only owns a marked block inside them.
shared='AGENTS.md CLAUDE.md'
# Installed by earlier versions and no longer used.
retired='
.github/instructions/rdd.instructions.md
.github/skills/rdd-semantic-check/SKILL.md
'

fail() {
    printf 'RDD setup stopped, nothing was changed: %s\n' "$1" >&2
    exit 1
}

exists() { [ -e "$1" ] || [ -L "$1" ]; }

revision=$(git -C "$metamodel" rev-parse --verify HEAD 2>/dev/null) ||
    fail "run this script from a Git clone of rdd-metamodel, so that the installed version is known."
[ "$target" != "$metamodel" ] || fail "run this script from the root of your own project."

# Prints a template with the revision filled in.
render() {
    sed "s/@RDD_REVISION@/$revision/" "$templates/$1"
}

# True when a file is exactly as some version of the metamodel installed it.
is_unchanged() {
    hash=$(sed 's/^revision=[0-9a-f][0-9a-f]*$/revision=@RDD_REVISION@/' "$1" |
        git -C "$metamodel" hash-object --stdin)
    git -C "$metamodel" cat-file -e "$hash" 2>/dev/null
}

begin_count() { grep -c '^<!-- rdd-begin' "$1" || true; }
end_count() { grep -c '^<!-- rdd-end' "$1" || true; }

# Look for every problem before writing anything.
for file in $managed $shared $retired .rdd/README.md .rdd/goals/x .rdd/requirements/x .rdd/adrs/x; do
    parent=$(dirname -- "$target/$file")
    while ! exists "$parent"; do parent=$(dirname -- "$parent"); done
    real=$(CDPATH= cd -- "$parent" 2>/dev/null && pwd -P) || fail "$parent is not a directory."
    case $real/ in
    "$target"/*) ;;
    *) fail "$file would be written outside this project, through a link to $real." ;;
    esac
done
for file in $managed .rdd/README.md; do
    if [ -L "$target/$file" ] || { exists "$target/$file" && [ ! -f "$target/$file" ]; }; then
        fail "$file is not a regular file."
    fi
    ! exists "$target/$file.rdd-old" || fail "merge what you need from $file.rdd-old and delete it first."
done
for file in $shared; do
    exists "$target/$file" || continue
    [ -f "$target/$file" ] || fail "$file is not a readable file."
    case $(CDPATH= cd -- "$(dirname -- "$(readlink -f "$target/$file")")" && pwd -P)/ in
    "$target"/*) ;;
    *) fail "$file links to a file outside this project." ;;
    esac
    begin=$(begin_count "$target/$file")
    [ "$begin" = "$(end_count "$target/$file")" ] && [ "$begin" -le 1 ] ||
        fail "$file has damaged rdd-begin or rdd-end markers."
done

todo=
note() {
    todo="$todo
  - $1"
}

upgrade=no
if [ -f "$target/.rdd/README.md" ]; then upgrade=yes; fi
new=$(mktemp)
trap 'rm -f "${new:?}"' EXIT

for file in $managed; do
    destination=$target/$file
    render "$file" >"$new"
    if [ -f "$destination" ] && ! cmp -s "$new" "$destination" && ! is_unchanged "$destination"; then
        mv "$destination" "$destination.rdd-old"
        note "$file had local changes. They are in $file.rdd-old: move what you need outside RDD's files, then delete it."
    fi
    mkdir -p "$(dirname -- "$destination")"
    cat "$new" >"$destination"
done

for file in $retired; do
    exists "$target/$file" || continue
    if [ -f "$target/$file" ] && is_unchanged "$target/$file"; then
        rm -- "${target:?}/${file:?}"
        rmdir "$(dirname -- "$target/$file")" 2>/dev/null || true
    else
        note "$file is no longer used and has local changes. Move what you need to AGENTS.md, then delete it."
    fi
done

for file in $shared; do
    destination=$target/$file
    # A CLAUDE.md that is a link to AGENTS.md or already imports it needs no block.
    if [ "$file" = CLAUDE.md ] && exists "$destination" && [ "$(begin_count "$destination")" = 0 ]; then
        if [ -L "$destination" ] && [ "$(readlink -f "$destination")" = "$target/AGENTS.md" ]; then
            continue
        fi
        if grep -q '^@\(\./\)\{0,1\}AGENTS\.md[[:space:]]*$' "$destination"; then continue; fi
    fi
    if [ ! -f "$destination" ] || is_unchanged "$destination"; then
        render "$file" >"$new"
    elif [ "$(begin_count "$destination")" = 1 ]; then
        awk -v block="$templates/$file" '
            /^<!-- rdd-begin/ { while ((getline line < block) > 0) print line; skip = 1 }
            !skip { print }
            /^<!-- rdd-end/ { skip = 0 }
        ' "$destination" >"$new"
    else
        if grep -q 'rdd\.instructions\.md\|\.rdd/' "$destination"; then
            note "$file has older RDD guidance outside the marked block. Remove it, because the block replaces it."
        fi
        { cat "$destination"; echo; render "$file"; } >"$new"
    fi
    cat "$new" >"$destination"
done

if [ ! -f "$target/.rdd/README.md" ] || is_unchanged "$target/.rdd/README.md"; then
    render .rdd/README.md >"$target/.rdd/README.md"
elif ! grep -q 'WORKFLOW\.md' "$target/.rdd/README.md"; then
    note ".rdd/README.md is your index and was not changed. Replace its Conventions and AI collaboration sections with links to MODEL.md and WORKFLOW.md."
fi
for directory in goals requirements adrs; do
    mkdir -p "$target/.rdd/$directory"
    if [ -z "$(ls -A "$target/.rdd/$directory")" ]; then : >"$target/.rdd/$directory/.gitkeep"; fi
done

if [ "$upgrade" = yes ]; then
    note "Run sh .rdd/check.sh. If it reports artifacts in an older format, migrate them as docs/rdd-setup.md in rdd-metamodel describes."
else
    note "Ask your AI assistant to help you write the first goal."
fi
note "If this project publishes automatically, make publishing depend on the RDD check, as docs/rdd-setup.md in rdd-metamodel describes."
printf 'RDD %s installed in %s\nNext:%s\n' "$revision" "$target" "$todo"

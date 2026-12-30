#!/bin/sh
set -eu

script_dir=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
template_dir="$script_dir/../templates/rdd"
target_dir=$(pwd -P)

if [ ! -d "$template_dir" ]; then
    echo "RDD setup templates not found: $template_dir" >&2
    exit 1
fi

files='
AGENTS.md
.github/instructions/rdd.instructions.md
.github/skills/rdd-semantic-check/SKILL.md
.rdd/README.md
.rdd/MODEL.md
.rdd/goals/.gitkeep
.rdd/requirements/.gitkeep
.rdd/adrs/.gitkeep
.rdd/templates/goal.md
.rdd/templates/requirement.md
.rdd/templates/adr.md
'

conflicts=
for file in $files; do
    if [ -e "$target_dir/$file" ] || [ -L "$target_dir/$file" ]; then
        conflicts="$conflicts
  $file"
    fi
done

if [ -n "$conflicts" ]; then
    printf 'RDD setup stopped: these paths already exist and will not be overwritten:%s\n' "$conflicts" >&2
    echo "Integrate the RDD guidance with existing files, then rerun the setup." >&2
    exit 1
fi

for file in $files; do
    destination="$target_dir/$file"
    mkdir -p "$(dirname -- "$destination")"
    cp "$template_dir/$file" "$destination"
done

printf 'RDD setup complete in %s\n' "$target_dir"
printf 'Review .rdd/README.md, then record the project goal and requirements with the AI assistant.\n'

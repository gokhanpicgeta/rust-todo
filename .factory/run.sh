#!/bin/bash
export PATH=$HOME/.nix-profile/bin:$HOME/.cargo/bin:$PATH
cd ~/factory/worktrees/issue-3-482b7d46
rm -f .factory/status
claude --dangerously-skip-permissions -p "$(cat .factory/task.md)"
if [ $? -eq 0 ]; then
    echo done > .factory/status
else
    echo failed > .factory/status
fi

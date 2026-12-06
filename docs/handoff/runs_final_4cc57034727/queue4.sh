#!/bin/bash
BIN_B=/home/briansrls/.worktrees/gunbc/base-n7-target/release/gunbc
B=/home/briansrls/.worktrees/gunbc/base-n7
BIN_H=/home/briansrls/.worktrees/gunbc/jolly-cat-313/ctarget/release/gunbc
WT=/home/briansrls/.worktrees/gunbc/jolly-cat-313
SHA_B=87094343f51
SHA_H=4cc57034727acd385fdd0350c058c01f8e4b89eb
cd $B
GITHUB_SHA=$SHA_B GUNBC_ROOT=$B $BIN_B test //v2/test/claim/native_census/ambient_deletion_pair_kernel_type:all > /tmp/kerneltype_base2.log 2>&1; echo "EXIT=$?" >> /tmp/kerneltype_base2.log
cd $WT
GITHUB_SHA=$SHA_H GUNBC_ROOT=$WT $BIN_H test //v2/test/claim/native_census/ambient_deletion_pair_kernel_type:all > /tmp/kerneltype_head2.log 2>&1; echo "EXIT=$?" >> /tmp/kerneltype_head2.log
echo DONE > /tmp/queue4.done

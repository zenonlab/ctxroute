---
match: ["split-scope-pure.js","split-scope.test.js"]
mode: "smart"
threshold: 30
---
# split-scope-pure.js — an action is SPLIT once, never once per frame (2/6)
responses of every action, the same digest in all four runs.
🔑 **WHY THE RECOMPUTATION EXISTS, and it must NOT be "fixed" on the other lane.** The split is
deterministic BY DESIGN so that N separate PROCESSES agree on it without coordinating: on the spawn
lane the frames really are N processes with no shared memory, and determinism is what replaces an
authority there. The daemon is ONE process with ONE memory, so every recomputation past the first is
inherited waste — and only a LONG-LIVED process can know that two requests belong to one action.
🔑 **WHY IT IS NOT A LATENCY QUESTION**: the daemon is SINGLE-THREADED, so every millisecond here is
a millisecond it accepts nobody and does not drain its sockets — and Windows then refuses

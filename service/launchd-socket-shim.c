/*
 * =======================================================================
 * launchd-socket-shim - hands launchd's listening sockets to the daemon
 * (`ctxroute daemon`, the ONE shipped binary), then gets out of the way.
 * macOS ONLY.
 * =======================================================================
 *
 * KEY: WHY THIS FILE EXISTS, IN ONE SENTENCE. Linux closes the daemon's
 *    stale-code window because systemd owns the listening socket and hands it
 *    over through an ENVIRONMENT protocol any language can read. launchd has
 *    the same capability - the `Sockets` key - but its hand-over goes through
 *    `launch_activate_socket`, a C function. There is no environment protocol
 *    on this platform, so nothing a process can read without calling into
 *    that framework (the JavaScript daemon this was written for could not at
 *    all). This shim is the translation, and it is the ONLY reason it exists:
 *    it turns launchd's C hand-over into the environment protocol the daemon
 *    ALREADY implements for systemd (crates/ctxroute-daemon/src/lanes.rs).
 *
 * STOP: ZERO ENGINE LINES. The daemon is not modified for macOS and must not be:
 *    it reads `LISTEN_FDS`/`LISTEN_PID` and takes descriptor 3 onwards exactly
 *    as sd_listen_fds(3) specifies (Node's `inheritedFd()`, ported as
 *    `inherited_fd_count` in crates/ctxroute-daemon/src/lanes.rs). This file makes macOS look like the
 *    world that function already knows. If you ever find yourself adding a
 *    macOS branch to the daemon, you are in the wrong layer - the whole point
 *    is that the daemon never learns which supervisor started it.
 *
 * STOP: NO DEPENDENCY, NO SIGNING, NO ADDON. `launch_activate_socket` lives in
 *    libSystem, which every Mac has; this compiles with the `cc` shipped by the
 *    Command Line Tools and links nothing. The one npm package that wrapped
 *    this call is DEAD (last publish 2019-04-28, prebuilts stopping at Node 12 /
 *    x64, never an arm64 build) and a native addon was refused outright: this
 *    framework must install from a plain clone. A ~40-line executable that
 *    `execv`s is not an addon - it never enters the daemon's process at all,
 *    it BECOMES it.
 *
 * WARNING: IT IS NOT A SUPERVISOR, AND MUST NEVER BECOME ONE. It does not fork, does
 *    not wait, does not restart, does not write a PID file and does not ask
 *    whether anything is already running. It `execv`s, so after that line THIS
 *    PROCESS IS THE DAEMON - same pid, same descriptors, one entry in launchd's
 *    bookkeeping. A shim that stayed alive would insert exactly the layer this
 *    architecture deletes.
 *
 * MEASURE: THE PROTOCOL IS READ, NEVER SNIFFED - sd_listen_fds(3), systemd 261~rc1,
 *    page 2026-05-24: "#define SD_LISTEN_FDS_START 3", descriptors are "3, 4,
 *    5, 6, ..., if any", and the implementation "checks whether the $LISTEN_PID
 *    environment variable equals the daemon PID. If not, it returns
 *    immediately".
 *
 * STOP: THE PID WE PUBLISH IS OUR OWN, AND THAT IS THE LOAD-BEARING LINE OF THIS
 *    FILE - not a formality. `LISTEN_FDS`/`LISTEN_PID` are ORDINARY environment
 *    variables, so they are INHERITED by every descendant. Without the pid, a
 *    process whose PARENT was socket-activated would read "there is a socket on
 *    fd 3" and listen on a descriptor nobody ever gave it - answering, or
 *    failing to answer, on somebody else's socket, SILENTLY. That is the entire
 *    reason the protocol carries a pid at all, and it is why writing the pid
 *    here is a correctness requirement rather than a courtesy.
 * OK: `execv` PRESERVES THE PID, which is what makes this legal: the process that
 *    calls `setenv` and the daemon process that later compares against
 *    its own pid are the SAME process, wearing a different program. Writing the pid AFTER
 *    the exec would be impossible; writing a different one would be the defect
 *    above, deliberately introduced.
 *
 * WARNING: FAIL LOUDLY, NEVER FALL BACK. If launchd hands us no socket we exit
 *    non-zero and say so on stderr (launchd routes it to the unified log). We
 *    do NOT quietly `execv` the daemon anyway: it would then bind the port itself,
 *    the plist's socket would sit unused, the window this file exists to close
 *    would be silently open, and every observable would look perfect. A loud
 *    failure is the only honest outcome here.
 *
 * WARNING: `Listeners` IS A NAME, AND IT IS SHARED WITH THE PLIST. It is the key of
 *    the dictionary under `Sockets` in `com.ctxroute.http.plist`; changing one
 *    without the other yields "no such socket" at every activation. Apple
 *    documents the shape in "Creating Launch Daemons and Agents".
 *
 * RED: SOURCE STATUS, STATED AND NOT HIDDEN - the same caveat the plist carries.
 *    Apple's web copies of this material are ARCHIVED (that page last updated
 *    2016-09-13; TN2083 "no longer being updated"). The AUTHORITY for the
 *    installed system is `man launch_activate_socket` / `man launchd.plist` ON
 *    THE TARGET MAC. The one thing measured rather than read is the retrieval
 *    gap itself: on Node 22.15.1 (the runtime the daemon was first written
 *    for) the builtin modules expose NOTHING matching
 *    /launch|activate_socket|listen_fds/, which is why a C translation was the
 *    only road - and it stays the one road that keeps the daemon free of any
 *    macOS branch.
 *
 * WARNING: NEGATIVE-CHECK: this file is sabotaged by COPY, never in place. The CI job
 *    rewrites `getpid` to `getppid` into a copy under the OS tmpdir and demands
 *    that the macOS job go RED - the pid comparison then fails inside the
 *    daemon, it falls back to binding the port, launchd is already holding it,
 *    and the daemon dies on EADDRINUSE. Never add a sabotage switch to this source:
 *    a broken build must be impossible to ship, not merely discouraged.
 * =======================================================================
 */

#include <launch.h>

#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

/*
 * WARNING: sd_listen_fds(3), verbatim: "#define SD_LISTEN_FDS_START 3". Not a guess
 *    and not a coincidence - 0/1/2 are stdin/stdout/stderr, so the first passed
 *    descriptor is necessarily the fourth. The same constant is named
 *    `SD_LISTEN_FDS_START` in crates/ctxroute-daemon/src/lanes.rs; they are two
 *    ends of ONE protocol and must never drift apart.
 */
#define SD_LISTEN_FDS_START 3

/*
 * WARNING: sysexits(3) values, used for what they mean and nothing else.
 *    EX_USAGE   - this program was called wrong (a broken plist, not a broken
 *                 machine).
 *    EX_CONFIG  - launchd gave us no socket: the `Sockets` key is missing,
 *                 misnamed, or this job was started outside launchd. It says
 *                 "the configuration cannot host this", never "the daemon is
 *                 broken".
 *    EX_OSERR   - the operating system refused a call that cannot legitimately
 *                 fail here (dup2, fcntl, setenv, execv).
 */
#define EX_USAGE  64
#define EX_OSERR  71
#define EX_CONFIG 78

int main(int argc, char *argv[]) {
    if (argc < 2) {
        fprintf(stderr,
                "launchd-socket-shim: usage: launchd-socket-shim <program> [args...]\n"
                "  It is meant to be the FIRST entry of ProgramArguments in\n"
                "  com.ctxroute.http.plist, followed by the ctxroute binary and its\n"
                "  program word, daemon.\n");
        return EX_USAGE;
    }

    /*
     * WARNING: THE ONE CALL THIS FILE EXISTS FOR. `launch_activate_socket` returns 0
     *    on success and an errno value otherwise - it does NOT set the global
     *    `errno`, so the message below reads the RETURN, never `errno`. Getting
     *    that backwards prints "Undefined error: 0" on the one failure anybody
     *    would ever need to read.
     */
    int *fds = NULL;
    size_t count = 0;
    int err = launch_activate_socket("Listeners", &fds, &count);
    if (err != 0) {
        fprintf(stderr,
                "launchd-socket-shim: launch_activate_socket(\"Listeners\") refused: %s\n"
                "  Either the plist declares no `Sockets`/`Listeners` dictionary, or this\n"
                "  program was started outside launchd. NOT falling back to letting the\n"
                "  daemon bind the port: that would leave the stale-code window silently open\n"
                "  while every observable looked healthy.\n",
                strerror(err));
        return EX_CONFIG;
    }
    if (count < 1) {
        fprintf(stderr,
                "launchd-socket-shim: launchd accepted the request and handed over 0\n"
                "  descriptors. There is nothing to listen on; refusing to continue.\n");
        free(fds);
        return EX_CONFIG;
    }

    /*
     * RED: EVERY DESCRIPTOR IS FORWARDED SINCE 2026-09-19 - this used to take
     *    `fds[0]` and state that the rest were ignored. That statement was
     *    honest while the plist declared ONE listener; the day the default
     *    became FOUR it turned into a boot failure, because the daemon compares
     *    the count it is handed against the count the configuration declares and
     *    REFUSES to start on a mismatch. Forwarding one of four is therefore not
     *    a smaller capacity, it is a service that never comes up.
     * STOP: THE RELOCATION PASS IS NOT DEFENSIVE PADDING - WITHOUT IT THIS CLOBBERS
     *    ITS OWN INPUT. launchd may hand descriptors that already sit inside the
     *    target range [3, 3+count). Duplicating in place, `dup2(5, 3)` followed
     *    by `dup2(3, 4)` would copy the socket ALREADY WRITTEN onto 3 instead of
     *    the one launchd put there - two descriptors pointing at one socket and
     *    another socket closed, with every observable looking healthy.
     * WARNING: IT ALSO RETIRES THE OLD `dup2(3, 3)` EDGE CASE, and that is why no
     *    branch remains: after relocation no source EQUALS its target, so every
     *    `dup2` really duplicates - and duplication is precisely what clears
     *    FD_CLOEXEC (POSIX: the new descriptor does not inherit it). launchd
     *    hands its descriptors with that flag SET, so a descriptor that was not
     *    duplicated would be closed by the `execv` below and the daemon would
     *    find nothing.
     * WARNING: THE ORDER launchd RETURNS THEM IN IS NOT RELIED UPON, and it does not
     *    need to be: every socket is served by the SAME handler sharing ONE
     *    sequencer table, so which port lands on which descriptor changes
     *    nothing. Do not add an ordering assumption here.
     */
    for (size_t i = 0; i < count; i += 1) {
        if (fds[i] >= SD_LISTEN_FDS_START
            && fds[i] < (int)(SD_LISTEN_FDS_START + (int)count)) {
            int moved = fcntl(fds[i], F_DUPFD, SD_LISTEN_FDS_START + (int)count);
            if (moved == -1) {
                fprintf(stderr,
                        "launchd-socket-shim: could not move descriptor %d out of the\n"
                        "  target range [%d, %d): %s\n",
                        fds[i], SD_LISTEN_FDS_START,
                        SD_LISTEN_FDS_START + (int)count, strerror(errno));
                free(fds);
                return EX_OSERR;
            }
            close(fds[i]);
            fds[i] = moved;
        }
    }

    for (size_t i = 0; i < count; i += 1) {
        int target = SD_LISTEN_FDS_START + (int)i;
        if (dup2(fds[i], target) == -1) {
            fprintf(stderr, "launchd-socket-shim: dup2 onto descriptor %d failed: %s\n",
                    target, strerror(errno));
            free(fds);
            return EX_OSERR;
        }
        close(fds[i]);
    }
    free(fds);

    /*
     * STOP: OUR OWN PID - read the header. `execv` keeps it, so the daemon process
     *    that compares `LISTEN_PID` against its own pid is literally this
     *    process. Publishing anything else (a parent's pid, a constant) is the
     *    defect the protocol carries a pid to prevent, and it is what the CI
     *    negative-check introduces into a COPY of this file.
     */
    char own_pid[32];
    snprintf(own_pid, sizeof own_pid, "%ld", (long)getpid());

    /*
     * WARNING: EXACTLY AS MANY DESCRIPTORS ARE ANNOUNCED AS WERE PLACED above (this
     *    line said "exactly one" until 2026-11-26, a sentence left over from the
     *    one-listener plist; the code below already announced `count`).
     *    Announcing more than we placed would send the daemon reading a
     *    descriptor nobody gave it.
     */
    /*
     * STOP: THE COUNT IS THE ONE launchd GAVE US, never a literal. It was `"1"`
     *    until 2026-09-19, which was true of a one-listener plist and became a
     *    lie the moment the plist declared four: the daemon would have adopted
     *    descriptor 3 alone, compared 1 against the 4 its configuration
     *    declares, and refused to start - with the sockets sitting right there,
     *    already bound and already handed over.
     */
    char handed[32];
    if (snprintf(handed, sizeof handed, "%zu", count) < 1) {
        fprintf(stderr, "launchd-socket-shim: could not render the descriptor count.\n");
        return EX_OSERR;
    }
    if (setenv("LISTEN_FDS", handed, 1) != 0 || setenv("LISTEN_PID", own_pid, 1) != 0) {
        fprintf(stderr, "launchd-socket-shim: setenv failed: %s\n", strerror(errno));
        return EX_OSERR;
    }

    /*
     * WARNING: `execv`, NEVER `fork` + `exec`, NEVER a shell. A fork would make this a
     *    supervisor and give launchd the wrong process to watch; a shell would
     *    change the process launchd supervises and this repository forbids
     *    shell indirection on every layer. `argv[1]` is the program and
     *    `&argv[1]` its argument vector, so the binary receives argv[0] = its own
     *    path, argv[1] = its program word, `daemon`.
     * WARNING: We do NOT unset the two variables (sd_listen_fds' unset_environment
     *    flag exists so CHILDREN do not inherit them); this daemon spawns none,
     *    and the daemon keeps the same choice on the systemd side.
     */
    execv(argv[1], &argv[1]);

    fprintf(stderr, "launchd-socket-shim: execv(\"%s\") failed: %s\n",
            argv[1], strerror(errno));
    return EX_OSERR;
}

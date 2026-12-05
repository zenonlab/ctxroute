---
match: ["worker-pool-pure.js","worker-pool-pure.test.js","thread-listener.test.js","server-thread.js","thread-pool-differential.test.js"]
mode: "smart"
threshold: 30
---
# multi-core — ONE THREAD, ITS OWN SOCKETS. And sockets are not threads. (9/13)
🔑 **SO THE ZERO IS NOT AN ABSENCE OF GAIN — IT IS A TAX THAT EQUALS THE GAIN, AND THE TAX HAS A
NAME**: the memoised PLAN crosses the channel as JSON **once per THREAD per action** (~365 KB on
that corpus), so four threads pay four serialisations where one thread paid none — the store used to
hand the very same object back by reference. That is where the second core goes.
✅ **THE REMEDY IS IDENTIFIED AND IT IS A SEPARATE CHANTIER, sized before being promised**: stop
sending the PLAN and send the FRAME — the owner splits once and answers "frame k of this invocation"
(~7.7 KB instead of ~365 KB, about forty times less across the wire). 🛑 It moves the split INTO the
owner, i.e. back onto a serialisation point, so it must be MEASURED before it is believed: ~1.7 ms

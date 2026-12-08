// A port for a server the harness starts (#133): printed when THETA_PORT_RANGE
// (`lo-hi`, this worktree's ports) is set, nothing when it is not, so that
//
//   port="$(node rust/scripts/replay/free-port.mjs)"
//   rust-anything app replay … ${port:+--port "$port"}
//
// passes a port of the range or leaves the choice to rust-anything as before
// (CI). Free on both loopback addresses when it was checked; the server binds
// it a moment later, and only this worktree picks from its range.
import net from "node:net";

const range = (process.env.THETA_PORT_RANGE ?? "").trim();
if (range === "") process.exit(0);
const match = /^(\d+)\s*-\s*(\d+)$/.exec(range);
const [from, to] = match ? [Number(match[1]), Number(match[2])] : [0, -1];
if (!(from > 0 && from <= to && to <= 65535)) {
  console.error(`THETA_PORT_RANGE=${JSON.stringify(range)}: expected lo-hi, two ports in order`);
  process.exit(2);
}

const free = (port, host) =>
  new Promise((resolve) => {
    const probe = net.createServer();
    probe.once("error", () => resolve(false));
    probe.listen({ port, host, exclusive: true }, () => probe.close(() => resolve(true)));
  });

for (let attempt = 0; attempt < 256; attempt++) {
  const port = from + Math.floor(Math.random() * (to - from + 1));
  if ((await free(port, "127.0.0.1")) && (await free(port, "::1"))) {
    console.log(port);
    process.exit(0);
  }
}
console.error(`no free port in THETA_PORT_RANGE=${range}`);
process.exit(1);

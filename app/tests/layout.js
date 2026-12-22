// Checks the Rust item layout and case fitting against the web page's own code
// on random lists:   node tests/layout.js [how many] [seed]
const fs = require("fs"), os = require("os"), path = require("path"), { execFileSync } = require("child_process");
const html = fs.readFileSync(path.join(__dirname, "../../case_studio.html"), "utf8");
const from = html.indexOf("/* Items: ready-made pockets"), to = html.indexOf("function makeItems()");
performance.now = () => 0;   // no time limits on either side
const c = new Function("PRESS", "LATCH", html.slice(html.indexOf("const ITEM_GROUPS", from), to) + "; return {ITEM, layItems, fitCase, heightNeeded};")(
  v => v.Lid_style === "press-fit", v => v.Lid_style !== "press-fit" && v.Include_latch);
const scad = fs.readFileSync(path.join(__dirname, "../../hinged_case.scad"), "utf8").split("/* [Hidden] */")[0];
const base = {};
for (const m of scad.matchAll(/^(\w+) = ([^;]+);/gm)) { try { base[m[1]] = JSON.parse(m[2]); } catch { } }
let s = Number(process.argv[3] || 7);
const R = (a, b) => { s = s * 48271 % 2147483647; return a + s % (b - a + 1); };
const ids = Object.keys(c.ITEM), jobs = [];
for (let k = 0; k < Number(process.argv[2] || 400); k++) {
  const values = { Inner_width: R(50, 200), Inner_depth: R(40, 140), Inner_height: R(30, 90), Lid_height: R(28, 48) / 2, Corner_radius: R(2, 20) / 2,
    Lid_style: R(0, 3) ? "hinged" : "press-fit", Include_latch: R(0, 3) > 0, Insert_finger_notches: R(0, 2) > 0, Insert_height: R(0, 4) ? 0 : R(8, 30),
    Latch_screw_length: [16, 20, 25, 30][R(0, 3)], Hinge_screw_length: [16, 20, 30, 40][R(0, 3)], Hinge_count: R(0, 5) ? 0 : 2,
    Pockets: R(0, 3) ? [] : [["rect", R(-30, 30), R(-20, 20), R(10, 40), R(10, 30), 8, 2]] };
  jobs.push({ values, gap: R(1, 9) / 10, items: [...Array(R(1, 4))].map(() => [ids[R(0, ids.length - 1)], R(1, 14), ["up", "flat"][R(0, 1)]]) });
}
const file = path.join(os.tmpdir(), `cs-layout-${process.pid}.json`);
fs.writeFileSync(file, JSON.stringify(jobs));
const t0 = Date.now();
const got = execFileSync(path.join(__dirname, "../target/release/layout.exe"), [file], { maxBuffer: 1e9 }).toString().trim().split("\n").map(x => JSON.parse(x));
const rustMs = Date.now() - t0;
fs.unlinkSync(file);
let bad = 0, pockets = 0, fitted = 0;
jobs.forEach((j, i) => {
  const v = { ...base, ...j.values, Item_gap: j.gap, Items: j.items.map(([id, n, lay]) => ({ id, n, lay })) };
  const l = c.layItems(v), f = c.fitCase(v), num = x => JSON.stringify(x, (k, y) => Object.is(y, -0) ? 0 : y);
  pockets += l.pockets.length; fitted += !!f;
  const want = [l.pockets, l.counts, f && Object.values(f), v.Items.map(x => c.heightNeeded(c.ITEM[x.id], x.lay, v) || null)];
  const have = [got[i].pockets, got[i].counts, got[i].fit, got[i].need];
  ["pockets", "counts", "fit", "height needed"].forEach((w, k) => {
    if (num(want[k]) !== num(have[k])) { bad++; if (bad < 8) console.log(i, w, num(want[k]).slice(0, 200), "| rust", num(have[k]).slice(0, 200)); }
  });
});
console.log(`${jobs.length} lists, ${pockets} pockets, ${fitted} fitted: ${bad} differences (Rust ${rustMs} ms, both ${Date.now() - t0} ms)`);
process.exit(bad ? 1 : 0);

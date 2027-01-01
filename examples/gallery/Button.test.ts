import { open, test } from "nsh/test";

test("a native button updates the TSX selection", async () => {
  const app = await open("./App.tsx", { platform: "windows", width: 720, height: 420 });
  await app.waitFor("Selected variant: filled");
  await app.press("role:button[Tonal]");
  await app.waitFor("Selected variant: tonal");
  await app.press("role:button[Outlined]");
  await app.waitFor("Selected variant: outlined");
});

test("themed controls follow seed, scheme, contrast and appearance", async () => {
  const app = await open("./App.tsx", { platform: "windows", width: 1120, height: 920 });
  await app.type("text:Filter components", "Colors");
  function checkSurfaces() {
    const bar = app.viewStyle("gallery-appbar");
    const sidebar = app.viewStyle("gallery-sidebar");
    const panel = app.viewStyle("gallery-panel");
    if (!bar?.backgroundColor || bar.backgroundColor !== sidebar?.backgroundColor) {
      throw new Error("The app bar and sidebar must share a background");
    }
    if (!panel?.cornerRadii?.every((radius) => radius > 0) || panel.backgroundColor === bar.backgroundColor) {
      throw new Error("The content panel needs rounded corners and a distinct surface");
    }
  }
  checkSurfaces();
  const label = app.layout("id:gallery-sidebar >> role:button[Colors] >> text:Colors");
  if (!label || label.hidden || label.clipped || label.width <= 0) {
    throw new Error("The sidebar destination label is not visible");
  }
  await app.press("id:gallery-sidebar >> role:button[Colors]");
  await app.waitFor("Seed");
  const primary = () => app.viewStyle("role:button[Filled]")?.backgroundColor;
  const initial = primary();
  if (!initial) throw new Error("Missing filled button background");
  await app.press("role:button[Teal]");
  const teal = primary();
  if (!teal || teal === initial) throw new Error("Seed did not change the primary color");
  const tonal = () => app.viewStyle("role:button[Tonal]")?.backgroundColor;
  const standardContainer = tonal();
  await app.press("role:button[Vibrant]");
  if (primary() === teal && tonal() === standardContainer) {
    throw new Error(`Vibrant did not update either role: ${teal}, ${standardContainer}`);
  }
  await app.press("role:button[Neutral]");
  const neutral = primary();
  if (!neutral || neutral === teal) throw new Error(`Scheme did not update: ${initial}, ${teal}, ${neutral}`);
  await app.press("role:button[High]");
  const high = primary();
  if (!high || high === neutral) throw new Error("Contrast did not update");
  await app.press("role:button[Dark theme]");
  checkSurfaces();
  if (primary() === high) throw new Error("Dark appearance did not update");
  await app.press("role:button[Light theme]");
  await app.press("role:button[Standard]");
  await app.press("role:button[Tonal spot]");
  await app.press("role:button[Expressive]");
  const expressive = primary();
  await app.press("role:button[Fidelity]");
  if (primary() === expressive) throw new Error("Fidelity did not update");
  await app.press("role:button[Tonal spot]");
  await app.press("role:button[System]");
  if (primary() !== initial) throw new Error("System palette was not restored");
});

test("gallery buttons inherit the system seed and nested themes stay local", async () => {
  const app = await open("./App.tsx", { platform: "windows", width: 1120, height: 920 });
  await app.type("text:Filter components", "ThemeProvider");
  await app.press("id:gallery-sidebar >> role:button[ThemeProvider]");
  await app.waitFor("Automatic");
  const background = (label: string) => app.viewStyle(`role:button[${label}]`)?.backgroundColor;
  const automatic = background("Automatic");
  const outer = background("Outer");
  if (!automatic || automatic !== background("Inner")) throw new Error("Incorrect default seed");
  if (!outer || outer === automatic || outer !== background("Sibling")) {
    throw new Error("Theme escaped its scope");
  }
});

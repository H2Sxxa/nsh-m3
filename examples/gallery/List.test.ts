import { open, test } from "nsh/test";

test("a toggle row has one accessible control and responds across its width", async () => {
  const app = await open("./App.tsx", { platform: "windows", width: 1120, height: 920 });
  await app.type("text:Filter components", "List");
  await app.press("id:gallery-sidebar >> role:button[List & Divider]");
  await app.waitFor("Auto-join known networks");
  for (const selector of ["role:switch[Wi-Fi]", "role:checkbox[Auto-join known networks]"]) {
    const rect = app.layout(selector);
    const node = app.accessibility(selector);
    if (!rect || !node?.checked || node.children.length) {
      throw new Error(`Expected one accessible toggle: ${selector}`);
    }
    const y = rect.height / 2;
    await app.press(selector, { position: { x: rect.width - 36, y } });
    if (app.accessibility(selector)?.checked !== String(node.checked === "false")) {
      throw new Error(`Pressing the trailing indicator did not toggle ${selector}`);
    }
    await app.press(selector, { position: { x: 24, y } });
    if (app.accessibility(selector)?.checked !== node.checked) {
      throw new Error(`Pressing the headline did not toggle ${selector} back`);
    }
  }
});

test("an independent switch distinguishes taps from drags around the midpoint", async () => {
  const app = await open("./App.tsx", { platform: "windows", width: 1120, height: 920 });
  await app.type("text:Filter components", "Switch");
  await app.press("id:gallery-sidebar >> role:button[Switch, Checkbox & Radio]");
  const bluetooth = "role:switch[Bluetooth]";
  await app.waitFor(bluetooth);
  await app.drag(bluetooth, { x: 6 });
  if (app.accessibility(bluetooth)?.checked !== "false") throw new Error("Short drag toggled the switch");
  await app.drag(bluetooth, { x: 16 });
  if (app.accessibility(bluetooth)?.checked !== "true") throw new Error("Drag did not cross the midpoint");
  await app.press(bluetooth);
  if (app.accessibility(bluetooth)?.checked !== "false") throw new Error("Tap after drag did not toggle");
});

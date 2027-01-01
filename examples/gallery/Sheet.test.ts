import { expect, open, test } from "nsh/test";

test("the queue and sheet share one continuous drag and wheel movement", async () => {
  const app = await open("./App.tsx", { platform: "windows", width: 1120, height: 920, colorScheme: "light" });
  await app.type("text:Filter components", "Sheets");
  await app.press("id:gallery-sidebar >> role:button[Sheets]");
  await app.press("role:button[Open Queue]");
  const handle = "label:Sheet height";
  const frame = (selector: string) => {
    const rect = app.layout(selector);
    if (!rect) throw new Error(`Missing sheet element: ${selector}`);
    return rect;
  };
  await app.waitFor(handle);
  await app.wait(600);
  expect(frame(handle).width).toBe(640);
  expect(Math.round(frame(handle).y)).toBe(552);
  await app.press(handle);
  await app.waitFor("text:72%");
  const middle = frame(handle).y;
  const start = frame("Up next").y;
  expect(Math.round(middle)).toBe(258);

  // Expand to the top, then continue moving the queue without lifting.
  await app.dragAndHold("Up next", { y: -335 });
  expect(frame(handle).width).toBe(1120);
  expect(Math.round(frame("Up next").y - start)).toBe(-335);
  await app.drop();

  // Return the scrolled distance before pulling the sheet down. No event until release.
  await app.dragAndHold("Glasshouse", { y: 275 });
  expect(Math.round(frame(handle).y)).toBe(198);
  expect(app.texts()).toContain("Fullscreen");
  await app.wait(120);
  await app.drop();
  await app.waitFor("text:72%");

  await app.wheel("Up next", { y: 320 });
  await app.waitUntil(() => frame(handle).y === 0);
  expect(Math.round(frame("Up next").y - start)).toBe(-320);
  await app.wheel("Glasshouse", { y: -320 });
  await app.waitUntil(() => Math.abs(frame(handle).y - middle) < 1);
  expect(Math.round(frame("Up next").y - start)).toBe(0);

  await app.keyboard.press("escape");
  await app.waitFor(handle, { state: "gone" });
  await app.press("role:button[Open Queue]");
  await app.waitFor("text:40%");
  await app.wait(600);
  expect(Math.round(frame(handle).y)).toBe(552);
  await app.press(handle);
  await app.waitFor("text:72%");
  await app.keyboard.press("ArrowUp");
  await app.waitFor("text:Fullscreen");
  await app.keyboard.press("Home");
  await app.waitFor("text:40%");
  await app.wait(600);
  await app.drag(handle, { y: 160 });
  await app.waitFor(handle, { state: "gone" });

  await app.press("role:button[Open Bottom Sheet]");
  await app.waitFor("Share document");
  expect(app.layout(handle)).toBe(null);
  await app.press("role:button[Done]");
  await app.waitFor("Share document", { state: "gone" });
});

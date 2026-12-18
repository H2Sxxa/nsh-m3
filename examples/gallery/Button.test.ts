import { open, test } from "nsh/test";

test("a native button updates the TSX selection", async () => {
  const app = await open("./App.tsx", { platform: "windows", width: 720, height: 420 });
  await app.waitFor("Selected variant: filled");
  await app.press("role:button[Tonal]");
  await app.waitFor("Selected variant: tonal");
  await app.press("role:button[Outlined]");
  await app.waitFor("Selected variant: outlined");
});

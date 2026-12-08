/**
 * FORK-ONLY: Theta's own rules, beyond WCAG AA, REPORTED and not gated, as
 * `node scripts/a11y/check.mjs house` reports them for next-app's source:
 * text at 7:1 (WCAG 1.4.6, axe's `color-contrast-enhanced`), in the light
 * theme and with forced colours (Windows high contrast). Each finding is an
 * annotation on the test, which `rust/scripts/web/e2e.sh` prints.
 */
import { test } from "@playwright/test";
import { GROUPS, axeViolations, groupId } from "./helpers";

const PAGES = [
  { name: "/login", path: async () => "/login" },
  {
    name: "a group's documents",
    path: async (request: Parameters<typeof groupId>[0]) =>
      `/grupper/${await groupId(request, GROUPS.public.slug)}/dokumenter`,
  },
];

for (const { name, path } of PAGES) {
  for (const forced of [false, true]) {
    test(`house rules on ${name}${forced ? ", forced colours" : ""} (reported)`, async ({ page, request }) => {
      if (forced) await page.emulateMedia({ forcedColors: "active" });
      await page.goto(await path(request));
      await page.waitForLoadState("networkidle");
      const findings = await axeViolations(page, ["color-contrast-enhanced"]);
      for (const finding of findings) test.info().annotations.push({ type: "house", description: finding });
      test.info().annotations.push({ type: "house-count", description: String(findings.length) });
    });
  }
}

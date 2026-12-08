/**
 * FORK-ONLY: signing in through `/login` (see playwright.config.ts). Upstream
 * covers the form in `e2e-port/smoke.spec.ts` ("the login form signs a real
 * user in"), which the gate also runs; its check after the click ("Log ind"
 * is gone) also holds on a page that failed, so this one follows the session
 * to a page only a member can read.
 */
import { expect, test } from "@playwright/test";
import { GROUPS, PASSWORD, axeViolations, email, groupId, signInThroughTheForm } from "./helpers";

test("the form signs a member in, and the session reaches a private group's documents", async ({ page, request }) => {
  const id = await groupId(request, GROUPS.private.slug);
  await signInThroughTheForm(page, "mette", `/grupper/${id}/dokumenter`);
  await expect(page.getByRole("heading", { level: 1, name: GROUPS.private.name })).toBeVisible();
  await expect(page.getByText("Vagtplaner", { exact: true })).toBeVisible();
});

test("a wrong password is refused in words, and the form stays", async ({ page }) => {
  await page.goto("/login");
  await page.getByLabel("E-mail", { exact: true }).fill(email("ole"));
  await page.locator('input[autocomplete="current-password"]').fill(`${PASSWORD}-wrong`);
  await page.getByRole("button", { name: /^log ind$/i }).click();
  // By its words: next-app also has its route announcer, an empty `alert`.
  await expect(
    page.getByRole("alert").filter({ hasText: "Login fejlede. Tjek e-mailadresse og adgangskode." }),
  ).toBeVisible();
  await expect(page).toHaveURL(/\/login/);
});

test("the eye shows and hides the password", async ({ page }) => {
  await page.goto("/login");
  const field = page.locator('input[autocomplete="current-password"]');
  await field.fill("hemmeligt");
  const eye = page.getByRole("button", { name: "Vis adgangskode" });
  await expect(eye).toHaveAttribute("aria-pressed", "false");
  await eye.click();
  await expect(field).toHaveAttribute("type", "text");
  await eye.click();
  await expect(field).toHaveAttribute("type", "password");
});

test("axe finds nothing on /login (WCAG 2.1 A and AA)", async ({ page }) => {
  await page.goto("/login");
  await expect(page.getByLabel("E-mail", { exact: true })).toBeVisible();
  expect(await axeViolations(page)).toEqual([]);
});

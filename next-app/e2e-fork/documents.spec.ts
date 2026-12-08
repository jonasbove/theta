/**
 * FORK-ONLY: a group's document folders (see playwright.config.ts). No
 * upstream spec covers the documents tab. Who sees which folders is the
 * content rule: a member reads a private group's shelf, a stranger does not.
 */
import { expect, test } from "@playwright/test";
import { GROUPS, axeViolations, groupId, signInThroughTheForm } from "./helpers";

test("a public group's folders, signed out", async ({ page, request }) => {
  const id = await groupId(request, GROUPS.public.slug);
  await page.goto(`/grupper/${id}/dokumenter`);
  for (const folder of ["Referater", "Åbent hus", "billeder"]) {
    await expect(page.getByText(folder, { exact: true })).toBeVisible();
  }
  await expect(page.getByText("2 filer", { exact: true })).toBeVisible();
});

test("a private group's folders are not there for a stranger", async ({ page, request }) => {
  const id = await groupId(request, GROUPS.private.slug);
  await signInThroughTheForm(page, "ole", `/grupper/${id}/dokumenter`);
  await expect(page.getByText("Vagtplaner", { exact: true })).toHaveCount(0);
  await expect(page.getByText("Kontrakter", { exact: true })).toHaveCount(0);
});

test("axe finds nothing on a group's documents (WCAG 2.1 A and AA)", async ({ page, request }) => {
  const id = await groupId(request, GROUPS.public.slug);
  await page.goto(`/grupper/${id}/dokumenter`);
  await expect(page.getByText("Referater", { exact: true })).toBeVisible();
  expect(await axeViolations(page)).toEqual([]);
});

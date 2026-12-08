/**
 * FORK-ONLY: what the frontend gate's specs share. See playwright.config.ts.
 */
import { join } from "node:path";
import { expect, type APIRequestContext, type Page } from "@playwright/test";

/** The snapshot's personas (rust/scripts/replay/personas.mts). */
export const PASSWORD = "theta-test-1234";
export const email = (persona: string) => `${persona}@theta.test`;

/** The snapshot's groups, by their legacy slugs. */
export const GROUPS = {
  public: { slug: "haveklubben-oesterbro", name: "Haveklubben Østerbro" },
  private: { slug: "digitale-frivillige", name: "Digitale frivillige" },
} as const;

/** A group's id, read as the anonymous viewer (both slugs are listed). */
export async function groupId(request: APIRequestContext, slug: string): Promise<number> {
  const res = await request.get(`/api/v1/groups/${slug}`);
  expect(res.status(), `GET /api/v1/groups/${slug}`).toBe(200);
  return (await res.json()).data.id;
}

/** Sign in through the form, as a person would, and land on `to`. */
export async function signInThroughTheForm(page: Page, persona: string, to: string): Promise<void> {
  await page.goto(`/login?redirect=${encodeURIComponent(to)}`);
  await page.getByLabel("E-mail", { exact: true }).fill(email(persona));
  await page.locator('input[autocomplete="current-password"]').fill(PASSWORD);
  await page.getByRole("button", { name: /^log ind$/i }).click();
  await page.waitForURL((u) => u.pathname === to.split("?")[0], { timeout: 30_000 });
}

/** next-app's own axe-core (a devDependency of its axe tests). */
const AXE_SOURCE = join(__dirname, "../node_modules/axe-core/axe.min.js");

/**
 * axe-core on the page as the browser rendered it, with the WCAG 2.0 and 2.1
 * A and AA rules next-app's own axe tests run (`app/__tests__/axe/axe.ts`),
 * and colour contrast ON: a real browser computes the colours that jsdom
 * cannot, so the one rule those tests switch off for that reason is on here.
 */
export async function axeViolations(page: Page, rules?: string[]): Promise<string[]> {
  // Once nothing is fading in: a colour measured mid-animation is not the
  // colour anybody reads (next-app's rows arrive with a fade).
  await page.waitForFunction(() => document.getAnimations().every((a) => a.playState !== "running"));
  await page.addScriptTag({ path: AXE_SOURCE });
  return page.evaluate(async (only) => {
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    const axe = (window as any).axe;
    const results = await axe.run(document, {
      runOnly: only
        ? { type: "rule", values: only }
        : { type: "tag", values: ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"] },
      resultTypes: ["violations"],
    });
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    return results.violations.flatMap((v: any) =>
      // eslint-disable-next-line @typescript-eslint/no-explicit-any
      v.nodes.map((n: any) => `${v.id}: ${v.help}. ${n.html.slice(0, 160)}`),
    );
  }, rules);
}

import { test, expect } from "@playwright/test";
import AxeBuilder from "@axe-core/playwright";

test.describe("homepage", () => {
  test("should not have any automatically detectable accessibility issues", async ({
    page,
  }) => {
    await page.goto("http://127.0.0.1:8080/", { timeout: 20 * 60 * 1000 }); // Increase timeout to 20 minutes

    // Wait for the page to fully load
    let heroSection = page.locator("#hero");
    await heroSection.waitFor({ state: "visible" });

    const accessibilityScanResults = await new AxeBuilder({ page })
      .disableRules("color-contrast")
      .analyze();

    expect(accessibilityScanResults.violations).toEqual([]);
  });
});


test.describe("details", () => {
  test("should not have any automatically detectable accessibility issues", async ({
    page,
  }) => {
    await page.goto("http://127.0.0.1:8080/component/?name=calendar", { timeout: 20 * 60 * 1000 }); // Increase timeout to 20 minutes

    // Wait for the page to fully load
    let componentSection = page.getByRole("heading", { name: "calendar" });
    await componentSection.waitFor({ state: "visible" });

    const accessibilityScanResults = await new AxeBuilder({ page })
      .disableRules("color-contrast")
      .analyze();

    expect(accessibilityScanResults.violations).toEqual([]);
  });
});

test("preview player advances, pauses and resumes", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/");
  const player = page.locator(".dx-widget-card").filter({ hasText: "Midnight City" });
  const track = player.getByRole("slider", { name: "Track progress" });
  const trackPosition = async () => Number(await track.getAttribute("aria-valuenow"));
  await expect.poll(trackPosition).toBeGreaterThan(84.5);

  const toggle = player.getByRole("button", { name: "Play or pause" });
  await toggle.click();
  const paused = await trackPosition();
  await page.waitForTimeout(700);
  expect(await trackPosition()).toBe(paused);
  await toggle.click();
  await expect.poll(trackPosition).toBeGreaterThan(paused + 0.5);
});

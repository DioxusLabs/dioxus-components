import { test, expect } from "@playwright/test";

const URL = "http://127.0.0.1:8080/component/?name=date_picker&";

test("Delete and Backspace edit segments without panicking on empty values", async ({
  page,
}) => {
  const pageErrors: string[] = [];
  const panicLogs: string[] = [];
  page.on("pageerror", (error) => pageErrors.push(error.message));
  page.on("console", (msg) => {
    if (msg.text().includes("panicked at")) {
      panicLogs.push(msg.text());
    }
  });

  await page.goto(URL, { timeout: 20 * 60 * 1000, waitUntil: "networkidle" });

  const frame = page.locator("#component-preview-frame").first();
  const year = frame.locator('[role="spinbutton"][aria-label="year"]');
  const month = frame.locator('[role="spinbutton"][aria-label="month"]');
  const day = frame.locator('[role="spinbutton"][aria-label="day"]');

  await expect(year).toHaveText("YYYY", { timeout: 30000 });
  await expect(month).toHaveText("MM");
  await expect(day).toHaveText("DD");

  // Pressing Delete on empty segments must not panic or move focus backwards.
  await year.click();
  await expect(year).toBeFocused();
  await page.keyboard.press("Delete");
  await expect(year).toHaveText("YYYY");
  await expect(year).toBeFocused();

  await month.click();
  await expect(month).toBeFocused();
  await page.keyboard.press("Delete");
  await expect(month).toHaveText("MM");
  await expect(month).toBeFocused();

  // Populate year and month segments.
  await year.click();
  await page.keyboard.press("2");
  await expect(year).toHaveText("0002");
  await page.keyboard.press("0");
  await expect(year).toHaveText("0020");
  await page.keyboard.press("2");
  await expect(year).toHaveText("0202");
  await page.keyboard.press("6");
  await expect(year).toHaveText("2026");
  await expect(month).toBeFocused();

  await page.keyboard.press("1");
  await expect(month).toHaveText("01");
  await page.keyboard.press("2");
  await expect(month).toHaveText("12");
  await expect(day).toBeFocused();

  // Delete removes digits from the front without auto-advancing or panicking when empty.
  await month.click();
  await expect(month).toBeFocused();
  await page.keyboard.press("Delete");
  await expect(month).toHaveText("02");
  await expect(month).toBeFocused();

  await page.keyboard.press("Delete");
  await expect(month).toHaveText("MM");
  await expect(month).toBeFocused();

  await page.keyboard.press("Delete");
  await expect(month).toHaveText("MM");
  await expect(month).toBeFocused();

  // Backspace removes from the end, allows continuing to type, and moves focus back when empty.
  await year.click();
  await expect(year).toBeFocused();
  await page.keyboard.press("Backspace");
  await expect(year).toHaveText("0202");
  await page.keyboard.press("5");
  await expect(year).toHaveText("2025");
  await expect(month).toBeFocused();

  await page.keyboard.press("Backspace");
  await expect(month).toHaveText("MM");
  await expect(year).toBeFocused();

  // Control+Delete clears the entire segment while keeping focus on it.
  await page.keyboard.press("Control+Delete");
  await expect(year).toHaveText("YYYY");
  await expect(year).toBeFocused();

  expect(pageErrors).toEqual([]);
  expect(panicLogs).toEqual([]);
});

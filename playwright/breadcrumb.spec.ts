import { expect, test } from "@playwright/test";

test.use({ baseURL: process.env.PLAYWRIGHT_TEST_BASE_URL ?? "http://127.0.0.1:8080" });
const demo = "/component/block/?name=breadcrumb&variant=";

test("short path keeps ancestors linked and identifies the current page", async ({ page }) => {
  await page.goto(demo + "main");
  const trail = page.getByRole("navigation", { name: "Breadcrumb", exact: true });
  await expect(trail.getByRole("link")).toHaveText(["Home", "Documentation"]);
  await expect(trail.locator('[aria-current="page"]')).toHaveText("Breadcrumb");
  await expect(trail.getByRole("button")).toHaveCount(0);
  await trail.getByRole("link", { name: "Documentation" }).click();
  await expect(page).toHaveURL(url => url.pathname === "/docs");
});

test("hidden ancestors are keyboard accessible and remain navigation links", async ({ page }) => {
  await page.goto(demo + "collapsed");
  const trail = page.getByRole("navigation", { name: "Breadcrumb", exact: true });
  const more = trail.getByRole("button", { name: "More pages" });
  await expect(trail.getByRole("link")).toHaveText(["Home"]);
  await expect(trail.locator('[aria-current="page"]')).toHaveText("Inbox");

  await more.focus();
  await more.press("Enter");
  const panel = trail.getByRole("dialog", { name: "More pages" });
  await expect(more).toHaveAttribute("aria-expanded", "true");
  await expect(panel.getByRole("link")).toHaveText(["Demos", "Email client"]);
  await expect(panel.getByRole("link", { name: "Demos" })).toBeFocused();
  await page.keyboard.press("Tab");
  await expect(panel.getByRole("link", { name: "Email client" })).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(panel).toBeHidden();
  await expect(more).toBeFocused();
  await expect(more).toHaveAttribute("aria-expanded", "false");

  await more.click();
  await panel.getByRole("link", { name: "Demos" }).click();
  await expect(page).toHaveURL(url => url.pathname === "/demos");
});

test("the overflow fits beside either edge of a narrow viewport", async ({ page }) => {
  await page.setViewportSize({ width: 375, height: 720 });
  await page.goto(demo + "collapsed");
  const trail = page.getByRole("navigation", { name: "Breadcrumb", exact: true });
  const more = trail.getByRole("button", { name: "More pages" });
  const panel = trail.getByRole("dialog", { name: "More pages" });
  await expect(trail.getByRole("list")).toHaveCSS("display", "flex");

  for (const dir of ["ltr", "rtl"]) {
    await trail.evaluate((element, direction) => {
      element.setAttribute("dir", direction);
      Object.assign(element.style, {
        position: "fixed",
        width: "max-content",
        insetBlockStart: "4rem",
        insetInlineEnd: "0",
      });
    }, dir);

    await more.press("Enter");
    await expect(panel).toBeInViewport({ ratio: 1 });
    await expect(panel.getByRole("link", { name: "Email client" })).toBeInViewport({ ratio: 1 });
    await page.keyboard.press("Escape");
    await expect(panel).toBeHidden();
  }
});

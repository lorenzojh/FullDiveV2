from playwright.sync_api import sync_playwright

class Browser:
    def __init__(self):
        self.runtime = None
        self.browser = None
        self.page = None

    def start(self):
        if self.page is not None:
            return

        self.runtime = sync_playwright().start()

        self.browser = self.runtime.chromium.launch(
            channel="chrome",
            headless=False
        )

        self.page = self.browser.new_page()

    def navigate(self, url):
        self.start()
        self.page.goto(
            url,
            wait_until="domcontentloaded",
            timeout=20000
        )
        return self.page.title()

    def inspect(self):
        self.start()
        return self.page.locator("body").aria_snapshot()[:6000]

    def read(self):
        self.start()
        return self.page.locator("body").inner_text()[:6000]

    def click(self, name):
        self.start()
        target = self.page.get_by_role(
            "button", name=name, exact=True
        )

        if target.count() == 0:
            target = self.page.get_by_role(
                "link", name=name, exact=True
            )

        if target.count() != 1:
            raise ValueError("Target missing or ambiguous")

        target.click(timeout=5000)
        return "Clicked " + name

    def scroll(self, amount=600):
        self.start()
        self.page.mouse.wheel(0, amount)
        return "Scrolled"

    def close(self):
        if self.browser:
            self.browser.close()
        if self.runtime:
            self.runtime.stop()

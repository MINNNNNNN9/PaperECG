"""Exercise the shipped Wasm ABI through the UI with generated images only."""
from base64 import b64decode
from csv import DictReader
from math import isclose
from pathlib import Path
from shutil import which
import sys
from playwright.sync_api import sync_playwright, expect


def export(page):
    with page.expect_download() as event:
        page.locator("#save").click()
    with Path(event.value.path()).open() as f:
        return list(DictReader(f))


def fixture(page, kind):
    # Known levels at y=50, 90 and 110 px on a neutral background. The
    # unprinted gap exercises the missing-data path independently of the demo.
    payload = page.evaluate("""kind=>{
        const c=document.createElement('canvas');
        c.width=800; c.height=160;
        const ctx=c.getContext('2d');
        ctx.fillStyle='#fff'; ctx.fillRect(0,0,800,160);
        if(kind!=='blank'){
          ctx.fillStyle='#111';
          ctx.fillRect(0,89,200,3);
          ctx.fillRect(200,49,200,3);
          ctx.fillRect(400,89,100,3);
          ctx.fillRect(520,109,100,3);
          ctx.fillRect(620,89,180,3);
        }
        return c.toDataURL('image/'+kind,0.95).split(',')[1];
    }""", kind)
    return b64decode(payload)


def test(page, url):
    errors, requests = [], []
    page.on("pageerror", lambda err: errors.append(str(err)))
    page.on("request", lambda r: requests.append(r.url))
    page.goto(url, wait_until="networkidle")
    page.set_default_timeout(5000)
    locator = page.locator
    expect(locator("#save")).to_be_enabled()
    expect(locator("#rate")).to_have_text("500 Hz")
    expect(locator("#duration")).to_have_text("5.00 s")
    if url.endswith("offline.html"):
        assert not any(r != url for r in requests if r.startswith("http")), requests
    requests.clear()
    data = export(page)
    assert len(data) == 2500 and isclose(float(data[-1]["time_s"]),4.998,abs_tol=1e-6)
    vmax = max(float(r["voltage_mV"]) for r in data)
    assert 0.8 < vmax < 1.2
    locator(".toggle").click()
    expect(locator("#compare")).to_be_visible()
    locator("#split").press("Home")
    assert locator("#split").input_value() == "0"
    locator("#plus").click()
    expect(locator("#scrollbar")).to_be_visible()
    locator("#chart").hover()
    expect(locator("#tip")).to_be_visible()
    locator("#minus").click()
    locator("#expand").click()
    expect(locator(".large")).to_be_visible()
    page.keyboard.press("Escape")
    locator("[name=speed][value='50'] + span").click()
    locator("[name=gain][value='20'] + span").click()
    data = export(page)
    assert isclose(max(float(r["voltage_mV"]) for r in data), vmax / 2, abs_tol=0.000002)
    assert isclose(float(data[-1]["time_s"]),2.499,abs_tol=1e-6)
    locator("#reset").click()
    for index in [1, 2, 0]:
        locator("#samples").click()
        locator(f"[data-sample='{index}']").click()
        expect(locator("#coverage")).to_have_text("100%")
    locator("#crop").click()
    locator("#rotate").click()
    for _ in range(3):
        locator("#rotate").click()
    rect = locator("#cropCanvas").bounding_box()
    page.mouse.move(rect["x"] + rect["width"] * .25, rect["y"] + 3)
    page.mouse.down()
    page.mouse.move(rect["x"] + rect["width"] * .75, rect["y"] + rect["height"] - 3, steps=4)
    page.mouse.up()
    locator("#apply").click()
    assert 1240 <= len(export(page)) <= 1260
    for kind in ["png", "jpeg", "webp", "blank"]:
        name = "fixture." + kind
        locator("#file").set_input_files({
            "name": name, "mimeType": "image/" + ("png" if kind == "blank" else kind),
            "buffer": fixture(page, kind)
        })
        expect(locator("#filename")).to_have_text(name)
        expect(locator("#save")).to_be_disabled()
        if kind == "blank":
            expect(locator("#coverage")).to_have_text("0%")
            continue
        locator("#ruler").click()
        rect = locator("#photo").bounding_box()
        for frac in [.25, .3]:
            page.mouse.click(rect["x"] + rect["width"] * frac, rect["y"] + 20)
        assert abs(float(locator("#pitch").input_value()) - 8) < .25
        locator("#pitch").fill("8")
        rows = export(page)
        assert len(rows) == 800
        assert float(rows[200]["time_s"]) == 1
        assert abs(float(rows[250]["voltage_mV"]) - .5) < .01
        assert abs(float(rows[550]["voltage_mV"]) + .25) < .01
        assert rows[510]["voltage_mV"] == ""
        locator("#pick").click()
        locator("#photo").click()
        expect(locator("#autoZero")).to_be_enabled()
        locator("#autoZero").click()
    locator("#lang").click()
    expect(locator("h1")).to_have_text("心電圖數位化")
    locator("#guide").click()
    expect(locator("#instructions")).to_be_visible()
    page.keyboard.press("Escape")
    for width in (320, 390, 820, 920, 1280):
        page.set_viewport_size({"width": width, "height": 800})
        assert page.evaluate("document.body.scrollWidth <= innerWidth"), width
    assert not errors, errors
    assert not requests, requests
    print("PASS", url, "No network requests during interaction.")


if __name__ == "__main__":
    with sync_playwright() as p:
        browser = p.chromium.launch(executable_path=which("chromium"))
        for target in sys.argv[1:] or ["http://127.0.0.1:4321/", "http://127.0.0.1:4321/PaperECG-offline.html"]:
            tab = browser.new_page(locale="en-US")
            test(tab, target)
            tab.close()
        browser.close()

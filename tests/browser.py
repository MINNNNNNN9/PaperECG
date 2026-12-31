"""Exercise the shipped Wasm ABI through the UI with generated images only."""
from base64 import b64decode, b64encode
from csv import DictReader
from math import isclose
from os import environ
from pathlib import Path
import sys
from playwright.sync_api import sync_playwright, expect


def export(page, button="#save"):
    with page.expect_download() as event:
        page.locator(button).click()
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


def turned(page, png, degrees, wash=False):
    """Rotate a page around its center, as if it was placed at an angle."""
    payload = page.evaluate("""async ([png, degrees, wash])=>{
        const img=new Image(); img.src='data:image/png;base64,'+png; await img.decode();
        const c=document.createElement('canvas');
        c.width=img.width+120; c.height=img.height+120;
        const ctx=c.getContext('2d');
        ctx.fillStyle='#fffaf7'; ctx.fillRect(0,0,c.width,c.height);
        ctx.translate(c.width/2,c.height/2); ctx.rotate(degrees*Math.PI/180);
        if(wash) ctx.filter='grayscale(1)';
        ctx.drawImage(img,-img.width/2,-img.height/2);
        return c.toDataURL('image/png').split(',')[1];
    }""", [b64encode(png).decode(), degrees, wash])
    return b64decode(payload)


def cropped(page, png, top):
    """Remove the upper part of a page, as by a careless crop."""
    payload = page.evaluate("""async ([png, top])=>{
        const img=new Image(); img.src='data:image/png;base64,'+png; await img.decode();
        const c=document.createElement('canvas');
        c.width=img.width; c.height=img.height-top;
        c.getContext('2d').drawImage(img,0,-top);
        return c.toDataURL('image/png').split(',')[1];
    }""", [b64encode(png).decode(), top])
    return b64decode(payload)


def with_rhythm(page, png):
    """Append a full-width rhythm row beneath a 3 x 4 sheet."""
    payload = page.evaluate("""async png=>{
        const img=new Image(); img.src='data:image/png;base64,'+png; await img.decode();
        const row=Math.round(img.height/3);
        const c=document.createElement('canvas');
        c.width=img.width; c.height=img.height+row;
        const ctx=c.getContext('2d');
        ctx.drawImage(img,0,0);
        ctx.drawImage(img,0,row,img.width,row,0,img.height,img.width,row);
        return c.toDataURL('image/png').split(',')[1];
    }""", b64encode(png).decode())
    return b64decode(payload)


def height(rows, lead):
    values = [float(r["voltage_mV"]) for r in rows if r["lead"] == lead and r["voltage_mV"]]
    return max(values) - min(values)


def test(page, url):
    errors, requests = [], []
    page.on("pageerror", lambda err: errors.append(str(err)))
    page.on("request", lambda r: requests.append(r.url) if not r.url.startswith("data:") else None)
    page.goto(url, wait_until="networkidle")
    page.set_default_timeout(5000)
    locator = page.locator
    expect(locator("#save")).to_be_enabled()
    if url.endswith("offline.html"):
        assert not any(r != url for r in requests if r.startswith("http")), requests
    requests.clear()
    names = "I II III aVR aVL aVF V1 V2 V3 V4 V5 V6".split()
    for index, layout, count in [(3, "3 × 4", 500), (4, "6 × 2", 1000), (5, "12 × 1", 2000)]:
        if index != 3:
            locator("#samples").click()
            locator(f"[data-sample='{index}']").click()
        expect(locator("#detected")).to_have_text(layout)
        expect(locator("#leadbuttons button")).to_have_count(12)
        rows = export(page)
        assert len(rows) == count*12
        assert [r["lead"] for r in rows[::count]] == names
        assert all(float(r["time_s"]) == 0 for r in rows[::count])
        assert len(export(page, "#saveOne")) == count
        locator("#leadbuttons button").nth(8).click()
        expect(locator("#activeLead")).to_have_text("V3")
        locator("#focusLead").click()
        expect(locator("#focusLead")).to_have_text("Full sheet")
        locator("#focusLead").click()
        locator(".toggle").click()
        expect(locator("#compare")).to_be_visible()
        locator(".toggle").click()
    page.locator("body").click(position={"x": 2, "y": 2})
    page.keyboard.press("ArrowRight")
    expect(locator("#activeLead")).to_have_text("V4")
    page.keyboard.press("ArrowLeft")
    expect(locator("#activeLead")).to_have_text("V3")
    page.keyboard.press("Space")
    expect(locator("#compare")).to_be_visible()
    page.keyboard.press("Space")
    expect(locator("#compare")).to_be_hidden()
    page.keyboard.press("+")
    expect(locator("#zoom")).to_have_text("2×")
    page.keyboard.press("-")
    expect(locator("#zoom")).to_have_text("1×")
    locator("#mapping").click()
    locator("#names select").first.select_option("III")
    locator("#confirmNames").click()
    swapped = export(page)
    assert swapped[0]["lead"] == "III" and swapped[4000]["lead"] == "I"
    locator("#layout").select_option("12")
    expect(locator("#detected")).to_have_text("12 × 1")
    expect(locator("#layoutInfo")).to_contain_text("Manual grid")
    locator("#samples").click()
    locator("[data-sample='3']").click()
    with page.expect_download() as event:
        locator("#samples").click()
        locator("#samplePng").click()
    png = Path(event.value.path()).read_bytes()
    locator("#file").set_input_files({"name":"roundtrip.png", "mimeType":"image/png","buffer":png})
    expect(locator("#filename")).to_have_text("roundtrip.png")
    expect(locator("#filename")).to_have_attribute("title", "roundtrip.png (2000 × 816)")
    expect(locator("#detected")).to_have_text("3 × 4")
    expect(locator("#alert")).to_be_hidden()
    upright = export(page)
    locator("#file").set_input_files({"name":"rhythm.png", "mimeType":"image/png","buffer":with_rhythm(page, png)})
    expect(locator("#filename")).to_have_text("rhythm.png")
    expect(locator("#detected")).to_have_text("3 × 4")
    expect(locator("#leadbuttons button")).to_have_count(13)
    locator("#leadbuttons button").nth(12).click()
    expect(locator("#activeLead")).to_have_text("R1")
    assert len(export(page, "#saveOne")) == 2000
    assert len(export(page)) == 500 * 12 + 2000
    # Before v0.3.0 a quarter of a degree could scale time and voltage fivefold.
    for degrees in (-2.5, -.25, .25, 1.2):
        name = f"turned{degrees}.png"
        locator("#file").set_input_files({"name":name, "mimeType":"image/png","buffer":turned(page, png, degrees)})
        expect(locator("#filename")).to_have_text(name)
        expect(locator("#detected")).to_have_text("3 × 4")
        expect(locator("#alert")).to_contain_text("Page tilt corrected")
        assert abs(float(locator("#pitch").input_value()) - 8) < .05
        rows = export(page)
        assert abs(len(rows) - len(upright)) <= 12*4, (degrees, len(rows))
        for lead in ("II", "V2", "V4"):
            assert abs(height(rows, lead) / height(upright, lead) - 1) < .08, (degrees, lead)
    # Black and white copies are leveled and scaled when grid evidence is clear.
    locator("#file").set_input_files({"name":"copy.png", "mimeType":"image/png","buffer":turned(page, png, 1.2, True)})
    expect(locator("#filename")).to_have_text("copy.png")
    expect(locator("#alert")).to_contain_text("Page tilt corrected")
    assert abs(float(locator("#pitch").input_value()) - 8) < .05
    expect(locator("#save")).to_be_enabled()
    # Without its first row, every lead would get a wrong name. The wide rest
    # must not pass as a single strip either.
    locator("#file").set_input_files({"name":"crop.png", "mimeType":"image/png","buffer":cropped(page, png, 260)})
    expect(locator("#filename")).to_have_text("crop.png")
    expect(locator("#detected")).to_have_text("—")
    expect(locator("#empty")).to_contain_text("Layout uncertain")
    expect(locator("#save")).to_be_disabled()
    expect(locator("#editor")).to_be_visible()
    page.keyboard.press("Escape")
    # A long, thin crop once stopped the engine until the page was reloaded.
    locator("#file").set_input_files({"name":"thin.png", "mimeType":"image/png","buffer":cropped(page, png, 776)})
    expect(locator("#filename")).to_have_text("thin.png")
    page.keyboard.press("Escape")
    locator("#file").set_input_files({"name":"roundtrip.png", "mimeType":"image/png","buffer":png})
    expect(locator("#filename")).to_have_text("roundtrip.png")
    expect(locator("#detected")).to_have_text("3 × 4")
    box = locator("#photo").bounding_box()
    locator("#photo").click(position={"x":box["width"]*.38, "y":box["height"]*.5})
    expect(locator("#activeLead")).to_have_text("aVL")
    locator("#samples").click()
    locator("[data-sample='0']").click()
    expect(locator("#rate")).to_have_text("500 Hz")
    expect(locator("#duration")).to_have_text("5.00 s")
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
    locator("#crop").click()
    locator("#perspective").click()
    expect(locator("#perspective")).to_have_attribute("aria-pressed", "true")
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
        if kind == "png":
            locator("[name=exportRate][value='500'] + span").click()
            resampled = export(page)
            assert len(resampled) == 1998 and isclose(float(resampled[1]["time_s"]), 0.002, abs_tol=1e-6)
            assert resampled[1275]["voltage_mV"] == ""
            assert abs(float(resampled[625]["voltage_mV"]) - .5) < .01
            locator("[name=exportRate][value='250'] + span").click()
            resampled250 = export(page)
            assert len(resampled250) == 999 and isclose(float(resampled250[1]["time_s"]), 0.004, abs_tol=1e-6)
            locator("[name=exportRate][value='0'] + span").click()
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
        browser = p.chromium.launch(executable_path=environ.get("CHROMIUM"))
        for target in sys.argv[1:] or ["http://127.0.0.1:4321/", "http://127.0.0.1:4321/PaperECG-offline.html"]:
            tab = browser.new_page(locale="en-US")
            test(tab, target)
            tab.close()
        browser.close()

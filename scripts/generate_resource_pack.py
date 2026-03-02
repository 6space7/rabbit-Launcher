#!/usr/bin/env python3
"""
Generate the Minecraft Rabbit custom resource pack.
Creates custom UI textures with a dark/green theme matching the launcher.
"""

import os
import zipfile
import json
import math
from PIL import Image, ImageDraw, ImageFont, ImageFilter

# === Color Palette (matching launcher theme) ===
BG_DARK = (18, 18, 24)           # #121218
BG_CARD = (30, 30, 40)           # #1E1E28
BG_ELEVATED = (40, 40, 52)      # #282834
ACCENT_GREEN = (74, 222, 128)    # #4ADE80
ACCENT_GREEN_DIM = (34, 120, 64) # #227840
ACCENT_GREEN_GLOW = (74, 222, 128, 80)
BORDER_SUBTLE = (55, 55, 70)     # #373746
BORDER_GREEN = (74, 222, 128, 120)
TEXT_PRIMARY = (240, 240, 245)
TEXT_SECONDARY = (160, 160, 175)
TEXT_MUTED = (100, 100, 115)
TRANSPARENT = (0, 0, 0, 0)
DARK_OVERLAY = (10, 10, 16)
SLOT_BG = (22, 22, 30)
SLOT_BORDER = (50, 50, 65)

# Output paths
SCRIPT_DIR = os.path.dirname(os.path.abspath(__file__))
PROJECT_DIR = os.path.dirname(SCRIPT_DIR)
ASSETS_DIR = os.path.join(PROJECT_DIR, "assets")
PACK_DIR = os.path.join(ASSETS_DIR, "resource_pack_build")
OUTPUT_ZIP = os.path.join(ASSETS_DIR, "minecraft-rabbit-pack.zip")


def ensure_dir(path):
    os.makedirs(path, exist_ok=True)


def draw_rounded_rect(draw, xy, radius, fill=None, outline=None, width=1):
    """Draw a rounded rectangle."""
    x0, y0, x1, y1 = xy
    if fill:
        # Main body
        draw.rectangle([x0 + radius, y0, x1 - radius, y1], fill=fill)
        draw.rectangle([x0, y0 + radius, x1, y1 - radius], fill=fill)
        # Corners
        draw.pieslice([x0, y0, x0 + 2*radius, y0 + 2*radius], 180, 270, fill=fill)
        draw.pieslice([x1 - 2*radius, y0, x1, y0 + 2*radius], 270, 360, fill=fill)
        draw.pieslice([x0, y1 - 2*radius, x0 + 2*radius, y1], 90, 180, fill=fill)
        draw.pieslice([x1 - 2*radius, y1 - 2*radius, x1, y1], 0, 90, fill=fill)
    if outline:
        # Top
        draw.line([x0 + radius, y0, x1 - radius, y0], fill=outline, width=width)
        # Bottom
        draw.line([x0 + radius, y1, x1 - radius, y1], fill=outline, width=width)
        # Left
        draw.line([x0, y0 + radius, x0, y1 - radius], fill=outline, width=width)
        # Right
        draw.line([x1, y0 + radius, x1, y1 - radius], fill=outline, width=width)
        # Corner arcs
        draw.arc([x0, y0, x0 + 2*radius, y0 + 2*radius], 180, 270, fill=outline, width=width)
        draw.arc([x1 - 2*radius, y0, x1, y0 + 2*radius], 270, 360, fill=outline, width=width)
        draw.arc([x0, y1 - 2*radius, x0 + 2*radius, y1], 90, 180, fill=outline, width=width)
        draw.arc([x1 - 2*radius, y1 - 2*radius, x1, y1], 0, 90, fill=outline, width=width)


def create_button_normal():
    """Create the normal (inactive) button texture - 200x20 RGBA."""
    img = Image.new("RGBA", (200, 20), TRANSPARENT)
    draw = ImageDraw.Draw(img)
    
    # Dark background with subtle gradient feel
    for y in range(20):
        # Slight vertical gradient: lighter at top, darker at bottom
        t = y / 19.0
        r = int(BG_CARD[0] + (BG_ELEVATED[0] - BG_CARD[0]) * (1 - t) * 0.5)
        g = int(BG_CARD[1] + (BG_ELEVATED[1] - BG_CARD[1]) * (1 - t) * 0.5)
        b = int(BG_CARD[2] + (BG_ELEVATED[2] - BG_CARD[2]) * (1 - t) * 0.5)
        draw.line([(0, y), (199, y)], fill=(r, g, b, 230))
    
    # Rounded border
    draw_rounded_rect(draw, (0, 0, 199, 19), radius=3, outline=BORDER_SUBTLE, width=1)
    
    # Subtle top highlight line (1px, semi-transparent)
    for x in range(3, 197):
        img.putpixel((x, 1), (255, 255, 255, 15))
    
    # Very subtle green accent on left edge
    for y in range(4, 16):
        img.putpixel((1, y), (*ACCENT_GREEN_DIM, 60))
    
    return img


def create_button_highlighted():
    """Create the highlighted/hovered button texture - 200x20 RGBA."""
    img = Image.new("RGBA", (200, 20), TRANSPARENT)
    draw = ImageDraw.Draw(img)
    
    # Slightly brighter background
    for y in range(20):
        t = y / 19.0
        base_r = int(BG_ELEVATED[0] + 8)
        base_g = int(BG_ELEVATED[1] + 10)
        base_b = int(BG_ELEVATED[2] + 8)
        # Add subtle green tint
        r = int(base_r + (1 - t) * 4)
        g = int(base_g + (1 - t) * 12)
        b = int(base_b + (1 - t) * 4)
        draw.line([(0, y), (199, y)], fill=(r, g, b, 240))
    
    # Green accent border
    draw_rounded_rect(draw, (0, 0, 199, 19), radius=3, outline=ACCENT_GREEN, width=1)
    
    # Brighter top highlight
    for x in range(3, 197):
        img.putpixel((x, 1), (*ACCENT_GREEN, 25))
    
    # Green accent on left edge (brighter)
    for y in range(4, 16):
        img.putpixel((1, y), (*ACCENT_GREEN, 100))
        img.putpixel((2, y), (*ACCENT_GREEN, 30))
    
    # Subtle bottom glow
    for x in range(3, 197):
        img.putpixel((x, 18), (*ACCENT_GREEN, 15))
    
    return img


def create_button_disabled():
    """Create the disabled button texture - 200x20 RGBA."""
    img = Image.new("RGBA", (200, 20), TRANSPARENT)
    draw = ImageDraw.Draw(img)
    
    # Very dark, muted background
    for y in range(20):
        r = int(BG_DARK[0] * 0.8)
        g = int(BG_DARK[1] * 0.8)
        b = int(BG_DARK[2] * 0.8)
        draw.line([(0, y), (199, y)], fill=(r, g, b, 180))
    
    # Muted border
    muted_border = (40, 40, 50)
    draw_rounded_rect(draw, (0, 0, 199, 19), radius=3, outline=muted_border, width=1)
    
    return img


def create_slider_handle():
    """Create custom slider handle - 8x20 RGBA."""
    img = Image.new("RGBA", (8, 20), TRANSPARENT)
    draw = ImageDraw.Draw(img)
    
    # Green accent handle
    draw_rounded_rect(draw, (0, 0, 7, 19), radius=2, fill=(*ACCENT_GREEN, 200))
    # Inner highlight
    for y in range(3, 17):
        img.putpixel((3, y), (255, 255, 255, 40))
        img.putpixel((4, y), (255, 255, 255, 40))
    
    return img


def create_slider_handle_highlighted():
    """Create highlighted slider handle - 8x20 RGBA."""
    img = Image.new("RGBA", (8, 20), TRANSPARENT)
    draw = ImageDraw.Draw(img)
    
    draw_rounded_rect(draw, (0, 0, 7, 19), radius=2, fill=(*ACCENT_GREEN, 255))
    for y in range(3, 17):
        img.putpixel((3, y), (255, 255, 255, 70))
        img.putpixel((4, y), (255, 255, 255, 70))
    
    return img


def create_text_field():
    """Create text field background - 200x20 RGBA."""
    img = Image.new("RGBA", (200, 20), TRANSPARENT)
    draw = ImageDraw.Draw(img)
    
    # Dark inset background
    draw_rounded_rect(draw, (0, 0, 199, 19), radius=2, fill=(15, 15, 20, 240))
    draw_rounded_rect(draw, (0, 0, 199, 19), radius=2, outline=(60, 60, 75), width=1)
    
    return img


def create_text_field_highlighted():
    """Create highlighted text field background - 200x20 RGBA."""
    img = Image.new("RGBA", (200, 20), TRANSPARENT)
    draw = ImageDraw.Draw(img)
    
    draw_rounded_rect(draw, (0, 0, 199, 19), radius=2, fill=(15, 15, 20, 250))
    draw_rounded_rect(draw, (0, 0, 199, 19), radius=2, outline=ACCENT_GREEN, width=1)
    
    return img


def create_edition_text():
    """Create custom 'Rabbit Edition' text to replace 'Java Edition' - 256x44 RGBA."""
    img = Image.new("RGBA", (256, 44), TRANSPARENT)
    draw = ImageDraw.Draw(img)
    
    # Try to use a pixel-style approach
    # The text "RABBIT EDITION" in a pixelated style
    text = "RABBIT EDITION"
    
    # Use default font at a reasonable size
    try:
        font = ImageFont.truetype("/System/Library/Fonts/Menlo.ttc", 14)
    except:
        font = ImageFont.load_default()
    
    # Get text size for centering
    bbox = draw.textbbox((0, 0), text, font=font)
    tw = bbox[2] - bbox[0]
    th = bbox[3] - bbox[1]
    x = (256 - tw) // 2
    y = (44 - th) // 2
    
    # Draw shadow
    draw.text((x + 1, y + 1), text, fill=(20, 20, 20, 200), font=font)
    # Draw text in green accent
    draw.text((x, y), text, fill=ACCENT_GREEN, font=font)
    
    return img


def create_options_background():
    """Create custom dark options background tile - 16x16 RGBA."""
    img = Image.new("RGBA", (16, 16), (0, 0, 0, 255))
    draw = ImageDraw.Draw(img)
    
    # Dark grid pattern
    for y in range(16):
        for x in range(16):
            # Checkerboard-ish pattern with very subtle variation
            base = 14
            if (x + y) % 2 == 0:
                val = base + 3
            else:
                val = base
            # Add very subtle noise
            noise = ((x * 7 + y * 13) % 5) - 2
            val = max(8, min(22, val + noise))
            img.putpixel((x, y), (val, val, val + 2, 255))
    
    return img


def create_hotbar():
    """Create custom hotbar texture - 182x22 RGBA."""
    img = Image.new("RGBA", (182, 22), TRANSPARENT)
    draw = ImageDraw.Draw(img)
    
    # Dark background with border
    draw.rectangle([0, 0, 181, 21], fill=(15, 15, 22, 220))
    draw.rectangle([0, 0, 181, 21], outline=(50, 50, 65, 200))
    
    # Inner subtle highlight
    draw.rectangle([1, 1, 180, 20], outline=(35, 35, 48, 100))
    
    # Slot dividers
    for i in range(1, 9):
        x = i * 20
        draw.line([(x, 1), (x, 20)], fill=(45, 45, 58, 150))
    
    # Subtle green accent line at bottom
    for x in range(1, 181):
        img.putpixel((x, 21), (*ACCENT_GREEN_DIM, 40))
    
    return img


def create_hotbar_selection():
    """Create custom hotbar selection highlight - 24x24 RGBA."""
    img = Image.new("RGBA", (24, 24), TRANSPARENT)
    draw = ImageDraw.Draw(img)
    
    # Green accent selection border
    draw.rectangle([0, 0, 23, 23], outline=ACCENT_GREEN)
    draw.rectangle([1, 1, 22, 22], outline=(*ACCENT_GREEN, 120))
    
    # Subtle inner glow
    for y in range(2, 22):
        for x in range(2, 22):
            img.putpixel((x, y), (*ACCENT_GREEN, 12))
    
    return img


def create_crosshair():
    """Create custom crosshair - 15x15 RGBA."""
    img = Image.new("RGBA", (15, 15), TRANSPARENT)
    
    center = 7
    
    # Clean thin crosshair with green tint
    # Horizontal line
    for x in range(3, 12):
        if x == center:
            continue
        img.putpixel((x, center), (*ACCENT_GREEN, 200))
    
    # Vertical line
    for y in range(3, 12):
        if y == center:
            continue
        img.putpixel((center, y), (*ACCENT_GREEN, 200))
    
    # Center dot
    img.putpixel((center, center), (255, 255, 255, 220))
    
    # Subtle outline/shadow for visibility
    for x in range(3, 12):
        if x != center:
            if center - 1 >= 0:
                px = img.getpixel((x, center - 1))
                if px[3] == 0:
                    img.putpixel((x, center - 1), (0, 0, 0, 60))
            if center + 1 < 15:
                px = img.getpixel((x, center + 1))
                if px[3] == 0:
                    img.putpixel((x, center + 1), (0, 0, 0, 60))
    
    for y in range(3, 12):
        if y != center:
            if center - 1 >= 0:
                px = img.getpixel((center - 1, y))
                if px[3] == 0:
                    img.putpixel((center - 1, y), (0, 0, 0, 60))
            if center + 1 < 15:
                px = img.getpixel((center + 1, y))
                if px[3] == 0:
                    img.putpixel((center + 1, y), (0, 0, 0, 60))
    
    return img


def create_experience_bar_background():
    """Create XP bar background - 182x5 RGBA."""
    img = Image.new("RGBA", (182, 5), TRANSPARENT)
    draw = ImageDraw.Draw(img)
    
    draw.rectangle([0, 0, 181, 4], fill=(15, 15, 22, 200))
    draw.rectangle([0, 0, 181, 4], outline=(40, 40, 52, 180))
    
    return img


def create_experience_bar_progress():
    """Create XP bar filled portion - 182x5 RGBA."""
    img = Image.new("RGBA", (182, 5), TRANSPARENT)
    draw = ImageDraw.Draw(img)
    
    # Green gradient fill
    for x in range(182):
        t = x / 181.0
        r = int(ACCENT_GREEN_DIM[0] + (ACCENT_GREEN[0] - ACCENT_GREEN_DIM[0]) * t)
        g = int(ACCENT_GREEN_DIM[1] + (ACCENT_GREEN[1] - ACCENT_GREEN_DIM[1]) * t)
        b = int(ACCENT_GREEN_DIM[2] + (ACCENT_GREEN[2] - ACCENT_GREEN_DIM[2]) * t)
        for y in range(5):
            img.putpixel((x, y), (r, g, b, 220))
    
    # Top highlight
    for x in range(1, 181):
        img.putpixel((x, 0), (255, 255, 255, 30))
    
    return img


def create_pack_icon():
    """Create pack.png icon - 64x64 RGBA with a rabbit silhouette."""
    img = Image.new("RGBA", (64, 64), BG_CARD + (255,))
    draw = ImageDraw.Draw(img)
    
    # Border
    draw.rectangle([0, 0, 63, 63], outline=ACCENT_GREEN)
    draw.rectangle([1, 1, 62, 62], outline=(*ACCENT_GREEN_DIM, 100))
    
    # Simple rabbit silhouette (pixelated style)
    # Body
    for y in range(30, 48):
        for x in range(22, 42):
            dist = math.sqrt((x - 32)**2 + (y - 39)**2)
            if dist < 11:
                img.putpixel((x, y), ACCENT_GREEN + (220,))
    
    # Head
    for y in range(22, 35):
        for x in range(26, 38):
            dist = math.sqrt((x - 32)**2 + (y - 28)**2)
            if dist < 7:
                img.putpixel((x, y), ACCENT_GREEN + (220,))
    
    # Left ear
    for y in range(10, 24):
        for x in range(27, 31):
            t = (24 - y) / 14.0
            w = 2.0 * (1 - t * 0.5)
            if abs(x - 29) < w:
                img.putpixel((x, y), ACCENT_GREEN + (220,))
    
    # Right ear
    for y in range(10, 24):
        for x in range(33, 37):
            t = (24 - y) / 14.0
            w = 2.0 * (1 - t * 0.5)
            if abs(x - 35) < w:
                img.putpixel((x, y), ACCENT_GREEN + (220,))
    
    # Eyes
    img.putpixel((30, 27), BG_DARK + (255,))
    img.putpixel((34, 27), BG_DARK + (255,))
    
    # Inner ears (pink-ish)
    for y in range(13, 22):
        img.putpixel((29, y), (200, 120, 140, 200))
        img.putpixel((35, y), (200, 120, 140, 200))
    
    # Text "MR" at bottom
    try:
        font = ImageFont.truetype("/System/Library/Fonts/Menlo.ttc", 9)
    except:
        font = ImageFont.load_default()
    draw.text((24, 52), "MR", fill=TEXT_PRIMARY, font=font)
    
    return img


def create_tab_header():
    """Create custom creative inventory tab header sprite."""
    img = Image.new("RGBA", (28, 32), TRANSPARENT)
    draw = ImageDraw.Draw(img)
    
    # Dark tab with green accent top
    draw.rectangle([0, 3, 27, 31], fill=(*BG_CARD, 240))
    draw.rectangle([0, 3, 27, 31], outline=BORDER_SUBTLE)
    # Green top accent
    draw.line([(1, 3), (26, 3)], fill=ACCENT_GREEN)
    
    return img


def create_scroll_bar():
    """Create scrollbar textures."""
    # Scrollbar background - 6x1
    bg = Image.new("RGBA", (6, 1), (*BG_DARK, 200))
    
    # Scrollbar handle - 6x1
    handle = Image.new("RGBA", (6, 1), (*BORDER_SUBTLE, 200))
    
    # Scrollbar handle hovered - 6x1
    handle_hover = Image.new("RGBA", (6, 1), (*ACCENT_GREEN_DIM, 200))
    
    return bg, handle, handle_hover


def create_checkbox():
    """Create checkbox textures - 20x20."""
    # Unchecked
    unchecked = Image.new("RGBA", (20, 20), TRANSPARENT)
    draw = ImageDraw.Draw(unchecked)
    draw_rounded_rect(draw, (2, 2, 17, 17), radius=2, fill=(15, 15, 20, 240))
    draw_rounded_rect(draw, (2, 2, 17, 17), radius=2, outline=BORDER_SUBTLE)
    
    # Checked
    checked = Image.new("RGBA", (20, 20), TRANSPARENT)
    draw = ImageDraw.Draw(checked)
    draw_rounded_rect(draw, (2, 2, 17, 17), radius=2, fill=(*ACCENT_GREEN_DIM, 240))
    draw_rounded_rect(draw, (2, 2, 17, 17), radius=2, outline=ACCENT_GREEN)
    # Checkmark
    draw.line([(6, 10), (9, 14)], fill=(255, 255, 255, 240), width=2)
    draw.line([(9, 14), (14, 6)], fill=(255, 255, 255, 240), width=2)
    
    # Highlighted unchecked
    hl_unchecked = Image.new("RGBA", (20, 20), TRANSPARENT)
    draw = ImageDraw.Draw(hl_unchecked)
    draw_rounded_rect(draw, (2, 2, 17, 17), radius=2, fill=(20, 20, 28, 240))
    draw_rounded_rect(draw, (2, 2, 17, 17), radius=2, outline=ACCENT_GREEN)
    
    # Highlighted checked
    hl_checked = Image.new("RGBA", (20, 20), TRANSPARENT)
    draw = ImageDraw.Draw(hl_checked)
    draw_rounded_rect(draw, (2, 2, 17, 17), radius=2, fill=(*ACCENT_GREEN, 240))
    draw_rounded_rect(draw, (2, 2, 17, 17), radius=2, outline=ACCENT_GREEN)
    draw.line([(6, 10), (9, 14)], fill=(255, 255, 255, 255), width=2)
    draw.line([(9, 14), (14, 6)], fill=(255, 255, 255, 255), width=2)
    
    return unchecked, checked, hl_unchecked, hl_checked


def create_container_background():
    """Create a dark container/inventory background slot pattern."""
    img = Image.new("RGBA", (176, 166), (*BG_CARD, 245))
    draw = ImageDraw.Draw(img)
    
    # Border
    draw.rectangle([0, 0, 175, 165], outline=BORDER_SUBTLE)
    # Inner border
    draw.rectangle([1, 1, 174, 164], outline=(*BG_ELEVATED, 200))
    
    # Title area
    draw.rectangle([7, 4, 168, 16], fill=(*BG_ELEVATED, 150))
    
    # Slot grid area (3x9 + hotbar)
    for row in range(3):
        for col in range(9):
            x = 7 + col * 18
            y = 17 + row * 18
            draw.rectangle([x, y, x + 16, y + 16], fill=(*SLOT_BG, 255))
            draw.rectangle([x, y, x + 16, y + 16], outline=(*SLOT_BORDER, 200))
    
    # Hotbar slots
    for col in range(9):
        x = 7 + col * 18
        y = 141
        draw.rectangle([x, y, x + 16, y + 16], fill=(*SLOT_BG, 255))
        draw.rectangle([x, y, x + 16, y + 16], outline=(*SLOT_BORDER, 200))
    
    return img


def create_social_interactions_background():
    """A dark panel for social interactions screen."""
    img = Image.new("RGBA", (236, 64), TRANSPARENT)
    draw = ImageDraw.Draw(img)
    draw.rectangle([0, 0, 235, 63], fill=(*BG_CARD, 220))
    draw.rectangle([0, 0, 235, 63], outline=(*BORDER_SUBTLE, 150))
    return img


def create_header_separator():
    """A thin green line separator."""
    img = Image.new("RGBA", (200, 2), TRANSPARENT)
    for x in range(200):
        # Fade in and out
        t = min(x / 30.0, (199 - x) / 30.0, 1.0)
        alpha = int(120 * t)
        img.putpixel((x, 0), (*ACCENT_GREEN, alpha))
        img.putpixel((x, 1), (*ACCENT_GREEN_DIM, alpha // 2))
    return img


def create_tooltip_background():
    """Create tooltip background texture."""
    img = Image.new("RGBA", (16, 16), (15, 15, 22, 240))
    draw = ImageDraw.Draw(img)
    draw.rectangle([0, 0, 15, 15], outline=(*ACCENT_GREEN_DIM, 180))
    return img


def generate_splash_texts():
    """Generate custom splash texts."""
    return """Rabbit powered!
Hop to it!
Now with more carrots!
Bunny approved!
Faster than a rabbit!
Rabbit hole edition!
No foxes allowed!
Thumper says hello!
Carrot-grade performance!
100% organic hops!
Down the rabbit hole...
Ears up, game on!
Cottontail certified!
Hoppy gaming!
Built different. Built rabbit.
Warren of possibilities!
Multiplied like rabbits!
Lucky rabbit's foot included!
Fluffy but fierce!
Nibbling through code!
Easter egg inside!
Bunny hop enabled!
Rabbit Launcher go brrr!
Not just a phase, mom!
Technically a mammal!
Powered by carrots and code!
Lagomorph approved!
Zero fox given!
"""


def build_pack():
    """Build the complete resource pack."""
    print("Building Minecraft Rabbit resource pack...")
    
    # Clean and create build dir
    import shutil
    if os.path.exists(PACK_DIR):
        shutil.rmtree(PACK_DIR)
    
    # Define all directories we need
    dirs = [
        "assets/minecraft/textures/gui/sprites/widget",
        "assets/minecraft/textures/gui/sprites/hud",
        "assets/minecraft/textures/gui/title",
        "assets/minecraft/textures/gui",
        "assets/minecraft/texts",
    ]
    
    for d in dirs:
        ensure_dir(os.path.join(PACK_DIR, d))
    
    # === pack.mcmeta ===
    pack_meta = {
        "pack": {
            "pack_format": 34,  # MC 1.21.x
            "supported_formats": {"min_inclusive": 9, "max_inclusive": 46},  # MC 1.16.2 through 1.21.4+
            "description": "\u00a7a\u00a7lMinecraft Rabbit\u00a7r\u00a77 - Custom UI Pack\n\u00a78Dark theme with green accents"
        }
    }
    with open(os.path.join(PACK_DIR, "pack.mcmeta"), "w") as f:
        json.dump(pack_meta, f, indent=2)
    print("  Created pack.mcmeta")
    
    # === pack.png ===
    pack_icon = create_pack_icon()
    pack_icon.save(os.path.join(PACK_DIR, "pack.png"))
    print("  Created pack.png")
    
    # === Button textures ===
    sprites_widget = os.path.join(PACK_DIR, "assets/minecraft/textures/gui/sprites/widget")
    
    create_button_normal().save(os.path.join(sprites_widget, "button.png"))
    create_button_highlighted().save(os.path.join(sprites_widget, "button_highlighted.png"))
    create_button_disabled().save(os.path.join(sprites_widget, "button_disabled.png"))
    print("  Created button textures")
    
    # Slider handle
    create_slider_handle().save(os.path.join(sprites_widget, "slider_handle.png"))
    create_slider_handle_highlighted().save(os.path.join(sprites_widget, "slider_handle_highlighted.png"))
    print("  Created slider textures")
    
    # Text field
    create_text_field().save(os.path.join(sprites_widget, "text_field.png"))
    create_text_field_highlighted().save(os.path.join(sprites_widget, "text_field_highlighted.png"))
    print("  Created text field textures")
    
    # Checkbox
    unchecked, checked, hl_unchecked, hl_checked = create_checkbox()
    ensure_dir(os.path.join(sprites_widget, "checkbox"))
    unchecked.save(os.path.join(sprites_widget, "checkbox", "checkbox.png"))
    checked.save(os.path.join(sprites_widget, "checkbox", "checkbox_selected.png"))
    hl_unchecked.save(os.path.join(sprites_widget, "checkbox", "checkbox_highlighted.png"))
    hl_checked.save(os.path.join(sprites_widget, "checkbox", "checkbox_selected_highlighted.png"))
    print("  Created checkbox textures")
    
    # === HUD textures ===
    sprites_hud = os.path.join(PACK_DIR, "assets/minecraft/textures/gui/sprites/hud")
    
    create_hotbar().save(os.path.join(sprites_hud, "hotbar.png"))
    create_hotbar_selection().save(os.path.join(sprites_hud, "hotbar_selection.png"))
    create_crosshair().save(os.path.join(sprites_hud, "crosshair.png"))
    create_experience_bar_background().save(os.path.join(sprites_hud, "experience_bar_background.png"))
    create_experience_bar_progress().save(os.path.join(sprites_hud, "experience_bar_progress.png"))
    print("  Created HUD textures")
    
    # === Title screen ===
    title_dir = os.path.join(PACK_DIR, "assets/minecraft/textures/gui/title")
    create_edition_text().save(os.path.join(title_dir, "edition.png"))
    print("  Created title screen textures")
    
    # === Options background ===
    gui_dir = os.path.join(PACK_DIR, "assets/minecraft/textures/gui")
    create_options_background().save(os.path.join(gui_dir, "options_background.png"))
    print("  Created options background")
    
    # === Header separator ===
    create_header_separator().save(os.path.join(gui_dir, "header_separator.png"))
    print("  Created header separator")
    
    # === Splash texts ===
    texts_dir = os.path.join(PACK_DIR, "assets/minecraft/texts")
    with open(os.path.join(texts_dir, "splashes.txt"), "w") as f:
        f.write(generate_splash_texts())
    print("  Created splash texts")
    
    # === Create the ZIP ===
    ensure_dir(ASSETS_DIR)
    if os.path.exists(OUTPUT_ZIP):
        os.remove(OUTPUT_ZIP)
    
    with zipfile.ZipFile(OUTPUT_ZIP, 'w', zipfile.ZIP_DEFLATED) as zf:
        for root, dirs_list, files in os.walk(PACK_DIR):
            for file in files:
                file_path = os.path.join(root, file)
                arcname = os.path.relpath(file_path, PACK_DIR)
                zf.write(file_path, arcname)
    
    # Report size
    size = os.path.getsize(OUTPUT_ZIP)
    print(f"\nResource pack created: {OUTPUT_ZIP}")
    print(f"Size: {size:,} bytes ({size/1024:.1f} KB)")
    
    # Cleanup build dir
    shutil.rmtree(PACK_DIR)
    print("Build directory cleaned up.")


if __name__ == "__main__":
    build_pack()

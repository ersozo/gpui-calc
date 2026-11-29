// Draws the app icon as a 1024x1024 PNG.
// Usage: swift scripts/make_icon.swift <output.png>
import AppKit

let out = CommandLine.arguments.count > 1 ? CommandLine.arguments[1] : "icon.png"
let size = 1024.0

let rep = NSBitmapImageRep(
    bitmapDataPlanes: nil, pixelsWide: Int(size), pixelsHigh: Int(size),
    bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false,
    colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: rep)

func color(_ hex: Int) -> NSColor {
    NSColor(srgbRed: CGFloat((hex >> 16) & 0xff) / 255,
             green: CGFloat((hex >> 8) & 0xff) / 255,
             blue: CGFloat(hex & 0xff) / 255, alpha: 1)
}

// macOS icon grid: 824pt body centred in 1024 canvas.
let inset = 100.0
let body = NSRect(x: inset, y: inset, width: size - 2 * inset, height: size - 2 * inset)
let bg = NSBezierPath(roundedRect: body, xRadius: 185, yRadius: 185)
NSGradient(starting: color(0x2c2c2e), ending: color(0x0a0a0a))!.draw(in: bg, angle: -90)

// 4 columns x 4 rows of keys, mirroring the app's colours.
let cols = 4, rows = 4
let key = 112.0, gap = 30.0, bottomPad = 90.0
let gridW = Double(cols) * key + Double(cols - 1) * gap
let left = body.minX + (body.width - gridW) / 2
let colours: [[Int]] = [
    [0xa5a5a5, 0xa5a5a5, 0xa5a5a5, 0xff9f0a],
    [0x3a3a3c, 0x3a3a3c, 0x3a3a3c, 0xff9f0a],
    [0x3a3a3c, 0x3a3a3c, 0x3a3a3c, 0xff9f0a],
    [0x3a3a3c, 0x3a3a3c, 0x3a3a3c, 0xff9f0a],
]
for r in 0..<rows {
    for c in 0..<cols {
        let x = left + Double(c) * (key + gap)
        let y = body.minY + bottomPad + Double(rows - 1 - r) * (key + gap)
        color(colours[r][c]).setFill()
        NSBezierPath(ovalIn: NSRect(x: x, y: y, width: key, height: key)).fill()
    }
}

// Display strip at the top.
let para = NSMutableParagraphStyle()
para.alignment = .right
let text = NSAttributedString(string: "42", attributes: [
    .font: NSFont.systemFont(ofSize: 170, weight: .light),
    .foregroundColor: NSColor.white,
    .paragraphStyle: para,
])
let gridTop = body.minY + bottomPad + Double(rows) * (key + gap) - gap
let textH = text.size().height
text.draw(in: NSRect(x: left, y: gridTop + 10, width: gridW - 8, height: textH))

NSGraphicsContext.current = nil
try! rep.representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: out))

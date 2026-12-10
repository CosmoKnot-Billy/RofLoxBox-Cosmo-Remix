// RofLoxBox Cosmo Remix icon, in Cosmo's flat night-sky style.
// Usage: swiftc -O cosmo-icon.swift -o /tmp/ci && /tmp/ci <a|b|c> <out.png>
//   a = a vinyl record as the planet, b = a jog wheel (a nod to RofLoxBox's own icon),
//   c = a record with a tonearm.
import AppKit

let args = CommandLine.arguments
let variantArg = args.count > 1 ? args[1] : "b"
// A variant can carry extras, e.g. "e+ring+star". "f" = all extras.
let variantParts = variantArg.split(separator: "+").map(String.init)
let variant = variantParts[0]
func extra(_ name: String) -> Bool { variant == "f" || variantParts.contains(name) }
let outPath = args.count > 2 ? args[2] : "icon_1024.png"

let size: CGFloat = 1024
let rep = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: Int(size), pixelsHigh: Int(size),
                           bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false,
                           colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
NSGraphicsContext.saveGraphicsState()
NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: rep)
let cg = NSGraphicsContext.current!.cgContext

func rgb(_ r: CGFloat, _ g: CGFloat, _ b: CGFloat, _ a: CGFloat = 1) -> NSColor {
    NSColor(srgbRed: r, green: g, blue: b, alpha: a)
}

// Repeatable "random" numbers, so the stars land in the same place every time.
var seed: UInt64 = 0x2545F4914F6CDD1D
func rand() -> CGFloat {
    seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17
    return CGFloat(seed % 100_000) / 100_000
}

// macOS icon grid: 824pt rounded square centred on a 1024 canvas.
let inset: CGFloat = 100
let tile = NSRect(x: inset, y: inset, width: size - inset * 2, height: size - inset * 2)
let shape = NSBezierPath(roundedRect: tile, xRadius: 185, yRadius: 185)

// Soft drop shadow under the tile.
NSGraphicsContext.saveGraphicsState()
let shadow = NSShadow()
shadow.shadowColor = NSColor.black.withAlphaComponent(0.35)
shadow.shadowBlurRadius = 28
shadow.shadowOffset = NSSize(width: 0, height: -12)
shadow.set()
NSColor.black.setFill()
shape.fill()
NSGraphicsContext.restoreGraphicsState()

func glowBlob(_ c: NSPoint, _ r: CGFloat, _ color: NSColor) {
    NSGradient(colors: [color, color.withAlphaComponent(0)])!
        .draw(fromCenter: c, radius: 0, toCenter: c, radius: r, options: [])
}

func star(_ p: NSPoint, _ r: CGFloat, _ alpha: CGFloat) {
    glowBlob(p, r * 3, NSColor.white.withAlphaComponent(alpha * 0.35))
    NSColor.white.withAlphaComponent(alpha).setFill()
    NSBezierPath(ovalIn: NSRect(x: p.x - r, y: p.y - r, width: r * 2, height: r * 2)).fill()
}

/// Four-pointed sparkle.
func sparkle(_ p: NSPoint, _ r: CGFloat, _ color: NSColor = .white) {
    glowBlob(p, r * 1.3, color.withAlphaComponent(0.45))
    let path = NSBezierPath()
    let w = r * 0.16
    path.move(to: NSPoint(x: p.x, y: p.y + r))
    path.curve(to: NSPoint(x: p.x + r, y: p.y), controlPoint1: NSPoint(x: p.x + w, y: p.y + w), controlPoint2: NSPoint(x: p.x + w, y: p.y + w))
    path.curve(to: NSPoint(x: p.x, y: p.y - r), controlPoint1: NSPoint(x: p.x + w, y: p.y - w), controlPoint2: NSPoint(x: p.x + w, y: p.y - w))
    path.curve(to: NSPoint(x: p.x - r, y: p.y), controlPoint1: NSPoint(x: p.x - w, y: p.y - w), controlPoint2: NSPoint(x: p.x - w, y: p.y - w))
    path.curve(to: NSPoint(x: p.x, y: p.y + r), controlPoint1: NSPoint(x: p.x - w, y: p.y + w), controlPoint2: NSPoint(x: p.x - w, y: p.y + w))
    color.setFill()
    path.fill()
}

func starfield(count: Int, avoid: NSRect? = nil) {
    for _ in 0..<count {
        let p = NSPoint(x: tile.minX + rand() * tile.width, y: tile.minY + rand() * tile.height)
        let r = 1.5 + pow(rand(), 3) * 5
        if let avoid, avoid.contains(p) { continue }
        star(p, r, 0.45 + rand() * 0.55)
    }
}

func symbol(_ name: String, pointSize: CGFloat, weight: NSFont.Weight, color: NSColor = .white) -> NSImage {
    let cfg = NSImage.SymbolConfiguration(pointSize: pointSize, weight: weight)
        .applying(.init(paletteColors: [color]))
    return NSImage(systemSymbolName: name, accessibilityDescription: nil)!.withSymbolConfiguration(cfg)!
}

func drawCentered(_ img: NSImage, centerX: CGFloat, centerY: CGFloat, alpha: CGFloat = 1,
                  glow: NSColor = NSColor.black.withAlphaComponent(0.25), blur: CGFloat = 18) {
    let s = img.size
    NSGraphicsContext.saveGraphicsState()
    let sh = NSShadow()
    sh.shadowColor = glow
    sh.shadowBlurRadius = blur
    sh.shadowOffset = glow == NSColor.black.withAlphaComponent(0.25) ? NSSize(width: 0, height: -8) : .zero
    sh.set()
    img.draw(in: NSRect(x: centerX - s.width / 2, y: centerY - s.height / 2, width: s.width, height: s.height),
             from: .zero, operation: .sourceOver, fraction: alpha)
    NSGraphicsContext.restoreGraphicsState()
}

/// An elliptical orbit ring, tilted. `front` draws only the half in front of the object.
func ring(center c: NSPoint, rx: CGFloat, ry: CGFloat, tilt: CGFloat, width: CGFloat,
          color: NSColor, front: Bool?) {
    NSGraphicsContext.saveGraphicsState()
    cg.translateBy(x: c.x, y: c.y)
    cg.rotate(by: tilt * .pi / 180)
    if let front {
        // Front = lower half of the ellipse (closer to the viewer).
        cg.clip(to: front ? CGRect(x: -rx * 2, y: -ry * 3, width: rx * 4, height: ry * 3)
                          : CGRect(x: -rx * 2, y: 0, width: rx * 4, height: ry * 3))
    }
    let path = NSBezierPath(ovalIn: NSRect(x: -rx, y: -ry, width: rx * 2, height: ry * 2))
    path.lineWidth = width
    color.setStroke()
    path.stroke()
    NSGraphicsContext.restoreGraphicsState()
}

func planet(_ c: NSPoint, _ r: CGFloat, light: NSColor, dark: NSColor) {
    NSGraphicsContext.saveGraphicsState()
    NSBezierPath(ovalIn: NSRect(x: c.x - r, y: c.y - r, width: r * 2, height: r * 2)).addClip()
    NSGradient(colors: [light, dark])!
        .draw(fromCenter: NSPoint(x: c.x - r * 0.4, y: c.y + r * 0.4), radius: 0, toCenter: c, radius: r * 1.1, options: [.drawsAfterEndingLocation])
    NSGraphicsContext.restoreGraphicsState()
}

NSGraphicsContext.saveGraphicsState()
shape.addClip()

let center = NSPoint(x: size / 2, y: size / 2)
// Flat night sky, as Cosmo's other icons (e + star + ring + nebula).
NSGradient(colors: [rgb(0.11, 0.10, 0.30), rgb(0.20, 0.13, 0.42)])!.draw(in: tile, angle: -90)
let cream = rgb(1.0, 0.93, 0.78)
let white = rgb(0.98, 0.96, 1.0)
let sky = rgb(0.16, 0.12, 0.36)
let coral = rgb(1.0, 0.55, 0.45)
let gold = rgb(1.0, 0.80, 0.45)
glowBlob(NSPoint(x: 330, y: 300), 420, rgb(0.85, 0.30, 0.60, 0.30))
glowBlob(NSPoint(x: 760, y: 720), 360, rgb(0.30, 0.40, 0.95, 0.25))
func dot(_ x: CGFloat, _ y: CGFloat, _ r: CGFloat, _ a: CGFloat = 1, _ c: NSColor = cream) {
    c.withAlphaComponent(a).setFill()
    NSBezierPath(ovalIn: NSRect(x: x - r, y: y - r, width: r * 2, height: r * 2)).fill()
}
func flatStar(_ x: CGFloat, _ y: CGFloat, _ r: CGFloat) {
    let p = NSPoint(x: x, y: y), w = r * 0.22
    let path = NSBezierPath()
    path.move(to: NSPoint(x: p.x, y: p.y + r))
    path.line(to: NSPoint(x: p.x + w, y: p.y + w)); path.line(to: NSPoint(x: p.x + r, y: p.y))
    path.line(to: NSPoint(x: p.x + w, y: p.y - w)); path.line(to: NSPoint(x: p.x, y: p.y - r))
    path.line(to: NSPoint(x: p.x - w, y: p.y - w)); path.line(to: NSPoint(x: p.x - r, y: p.y))
    path.line(to: NSPoint(x: p.x - w, y: p.y + w)); path.close()
    cream.setFill(); path.fill()
}
for (x, y, r) in [(210, 700, 5), (300, 810, 4), (420, 760, 6), (640, 830, 4), (840, 690, 5),
                  (870, 420, 4), (700, 230, 5), (520, 190, 4), (230, 330, 4), (160, 520, 3),
                  (800, 300, 3), (360, 240, 3), (580, 860, 3), (900, 560, 3)] as [(CGFloat, CGFloat, CGFloat)] {
    dot(x, y, r, 0.85)
}
flatStar(800, 230, 26)
flatStar(860, 620, 16)
// Crescent moon.
NSGraphicsContext.saveGraphicsState()
let mc = NSPoint(x: 770, y: 790), mr: CGFloat = 58
let moon = NSBezierPath(ovalIn: NSRect(x: mc.x - mr, y: mc.y - mr, width: mr * 2, height: mr * 2))
let bite = NSBezierPath(rect: tile)
bite.appendOval(in: NSRect(x: mc.x - mr + 34, y: mc.y - mr + 24, width: mr * 2, height: mr * 2))
bite.windingRule = .evenOdd
bite.addClip()
gold.setFill(); moon.fill()
NSGraphicsContext.restoreGraphicsState()
// Shooting star.
do {
    let head = NSPoint(x: 330, y: 760), tailEnd = NSPoint(x: 185, y: 845)
    let dx = head.x - tailEnd.x, dy = head.y - tailEnd.y, len = hypot(dx, dy)
    let nx = -dy / len, ny = dx / len, hw: CGFloat = 9
    let tail = NSBezierPath()
    tail.move(to: tailEnd)
    tail.line(to: NSPoint(x: head.x + nx * hw, y: head.y + ny * hw))
    tail.line(to: NSPoint(x: head.x - nx * hw, y: head.y - ny * hw))
    tail.close()
    NSGradient(colors: [cream.withAlphaComponent(0), cream.withAlphaComponent(0.9)])!
        .draw(in: tail, angle: atan2(dy, dx) * 180 / .pi)
    flatStar(head.x, head.y, 22)
}

let cc = NSPoint(x: size / 2, y: size / 2 - 40)
func circle(_ c: NSPoint, _ r: CGFloat) -> NSBezierPath {
    NSBezierPath(ovalIn: NSRect(x: c.x - r, y: c.y - r, width: r * 2, height: r * 2))
}
func strokeCircle(_ c: NSPoint, _ r: CGFloat, _ w: CGFloat, _ color: NSColor) {
    let p = circle(c, r); p.lineWidth = w; color.setStroke(); p.stroke()
}
func arc(_ c: NSPoint, _ r: CGFloat, from a: CGFloat, to b: CGFloat, _ w: CGFloat, _ color: NSColor) {
    let p = NSBezierPath()
    p.appendArc(withCenter: c, radius: r, startAngle: a, endAngle: b, clockwise: true)
    p.lineWidth = w; p.lineCapStyle = .round; color.setStroke(); p.stroke()
}
func record(_ c: NSPoint, _ r: CGFloat) {
    white.setFill(); circle(c, r).fill()
    for g in stride(from: r - 26, to: r * 0.42, by: -22) { strokeCircle(c, g, 4, sky.withAlphaComponent(0.22)) }
    // A flat shine: two arcs of grooves a shade lighter.
    coral.setFill(); circle(c, r * 0.32).fill()
    dot(c.x, c.y, 14, 1, sky)
}
func object() {
    switch variant {
    case "b":
        // Jog wheel: cream platter, coral/gold ring split like RofLoxBox's blue/orange,
        // a marker at the top and a dark centre.
        white.setFill(); circle(cc, 215).fill()
        for g in stride(from: CGFloat(190), to: 90, by: -24) { strokeCircle(cc, g, 4, sky.withAlphaComponent(0.18)) }
        arc(cc, 248, from: 92, to: -70, 30, gold)
        arc(cc, 248, from: -70, to: -268, 30, coral)
        let m = NSBezierPath(roundedRect: NSRect(x: cc.x - 10, y: cc.y + 150, width: 20, height: 52), xRadius: 10, yRadius: 10)
        coral.setFill(); m.fill()
        sky.setFill(); circle(cc, 72).fill()
        dot(cc.x, cc.y, 16, 1, white)
    case "c":
        record(cc, 245)
        // Tonearm: gold, from the top right onto the record.
        let pivot = NSPoint(x: cc.x + 230, y: cc.y + 215)
        dot(pivot.x, pivot.y, 30, 1, gold)
        let arm = NSBezierPath()
        arm.move(to: pivot)
        arm.line(to: NSPoint(x: cc.x + 210, y: cc.y - 40))
        arm.line(to: NSPoint(x: cc.x + 140, y: cc.y - 120))
        arm.lineWidth = 18; arm.lineCapStyle = .round; arm.lineJoinStyle = .round
        gold.setStroke(); arm.stroke()
        let head = NSBezierPath(roundedRect: NSRect(x: cc.x + 100, y: cc.y - 150, width: 60, height: 38), xRadius: 8, yRadius: 8)
        gold.setFill(); head.fill()
    default:
        record(cc, 255)
    }
}
let ringTilt: CGFloat = -12
ring(center: cc, rx: 370, ry: 128, tilt: ringTilt, width: 22, color: coral, front: false)
ring(center: cc, rx: 412, ry: 146, tilt: ringTilt, width: 7, color: gold, front: false)
object()
ring(center: cc, rx: 370, ry: 128, tilt: ringTilt, width: 22, color: coral, front: true)
ring(center: cc, rx: 412, ry: 146, tilt: ringTilt, width: 7, color: gold, front: true)
_ = center
NSGraphicsContext.restoreGraphicsState()
NSGraphicsContext.restoreGraphicsState()
try! rep.representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: outPath))
print("wrote \(outPath)")

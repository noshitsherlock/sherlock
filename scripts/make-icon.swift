import AppKit

// An original geometric mark: three local process tracks and their listening sockets.
let destination = URL(fileURLWithPath: CommandLine.arguments[1], isDirectory: true)
try FileManager.default.createDirectory(at: destination, withIntermediateDirectories: true)
for size in [16, 32, 128, 256, 512] {
    for scale in [1, 2] {
        let pixels = size * scale
        guard let rep = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: pixels, pixelsHigh: pixels,
            bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false,
            colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0),
            let context = NSGraphicsContext(bitmapImageRep: rep) else { fatalError("Cannot create icon bitmap") }
        NSGraphicsContext.saveGraphicsState()
        NSGraphicsContext.current = context
        context.cgContext.scaleBy(x: CGFloat(pixels) / 1024, y: CGFloat(pixels) / 1024)
        NSColor(srgbRed: 0.075, green: 0.12, blue: 0.18, alpha: 1).setFill()
        NSBezierPath(roundedRect: NSRect(x: 64, y: 64, width: 896, height: 896), xRadius: 200, yRadius: 200).fill()
        NSColor(srgbRed: 0.61, green: 0.79, blue: 1, alpha: 1).setStroke()
        for (y, end) in [(668.0, 668.0), (512.0, 520.0), (356.0, 668.0)] {
            let track = NSBezierPath()
            track.lineWidth = 34
            track.lineCapStyle = .round
            track.move(to: NSPoint(x: 270, y: y))
            track.line(to: NSPoint(x: end - 62, y: y))
            track.stroke()
            let socket = NSBezierPath(ovalIn: NSRect(x: end - 34, y: y - 34, width: 68, height: 68))
            socket.lineWidth = 24
            socket.stroke()
        }
        NSGraphicsContext.restoreGraphicsState()
        let suffix = scale == 2 ? "@2x" : ""
        let file = destination.appendingPathComponent("icon_\(size)x\(size)\(suffix).png")
        guard let png = rep.representation(using: .png, properties: [:]) else { fatalError("Cannot encode icon") }
        try png.write(to: file)
    }
}

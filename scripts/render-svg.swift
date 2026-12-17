// SPDX-License-Identifier: GPL-3.0-or-later
//
// Renders an SVG to a square PNG with AppKit, so no extra tools are needed.
// Usage: swift scripts/render-svg.swift <input.svg> <output.png> <size>
import AppKit

let arguments = CommandLine.arguments
guard arguments.count == 4, let size = Int(arguments[3]) else {
    print("usage: render-svg.swift <input.svg> <output.png> <size>")
    exit(1)
}
guard let image = NSImage(contentsOfFile: arguments[1]) else {
    print("cannot load \(arguments[1])")
    exit(1)
}
guard let bitmap = NSBitmapImageRep(
    bitmapDataPlanes: nil, pixelsWide: size, pixelsHigh: size, bitsPerSample: 8, samplesPerPixel: 4,
    hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0
) else {
    print("cannot create a \(size)x\(size) bitmap")
    exit(1)
}
NSGraphicsContext.saveGraphicsState()
NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: bitmap)
NSGraphicsContext.current?.imageInterpolation = .high
image.draw(in: NSRect(x: 0, y: 0, width: size, height: size))
NSGraphicsContext.restoreGraphicsState()
guard let png = bitmap.representation(using: .png, properties: [:]) else {
    print("cannot encode PNG")
    exit(1)
}
do {
    try png.write(to: URL(fileURLWithPath: arguments[2]))
} catch {
    print("cannot write \(arguments[2]): \(error)")
    exit(1)
}

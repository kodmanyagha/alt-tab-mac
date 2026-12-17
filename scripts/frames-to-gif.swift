// SPDX-License-Identifier: GPL-3.0-or-later
//
// Turns PNG frames into a looping GIF with ImageIO, so no extra tools are needed. Each frame is drawn
// centered on a dark background, at half its pixel size (the frames are rendered at Retina scale).
// Usage: swift scripts/frames-to-gif.swift <output.gif> <seconds-per-frame> <frame.png>...
import AppKit
import ImageIO

let padding = 32.0
let background = (top: NSColor(srgbRed: 0.42, green: 0.40, blue: 0.95, alpha: 1),
                  bottom: NSColor(srgbRed: 0.58, green: 0.20, blue: 0.92, alpha: 1))

func fail(_ message: String) -> Never {
    print(message)
    exit(1)
}

func composite(_ frame: NSImage, canvas: NSSize) -> CGImage {
    guard let bitmap = NSBitmapImageRep(
        bitmapDataPlanes: nil, pixelsWide: Int(canvas.width), pixelsHigh: Int(canvas.height), bitsPerSample: 8,
        samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0
    ) else { fail("cannot create the canvas") }
    NSGraphicsContext.saveGraphicsState()
    NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: bitmap)
    NSGraphicsContext.current?.imageInterpolation = .high
    NSGradient(starting: background.top, ending: background.bottom)?.draw(in: NSRect(origin: .zero, size: canvas), angle: -45)
    let size = NSSize(width: canvas.width - padding * 2, height: canvas.height - padding * 2)
    frame.draw(in: NSRect(origin: NSPoint(x: padding, y: padding), size: size))
    NSGraphicsContext.restoreGraphicsState()
    guard let image = bitmap.cgImage else { fail("cannot read the canvas") }
    return image
}

let arguments = CommandLine.arguments
guard arguments.count >= 4, let delay = Double(arguments[2]) else {
    fail("usage: frames-to-gif.swift <output.gif> <seconds-per-frame> <frame.png>...")
}
let frames = arguments.dropFirst(3).map { path -> NSImage in
    guard let image = NSImage(contentsOfFile: path), let rep = image.representations.first else { fail("cannot load \(path)") }
    image.size = NSSize(width: rep.pixelsWide / 2, height: rep.pixelsHigh / 2)
    return image
}
let canvas = NSSize(width: frames[0].size.width + padding * 2, height: frames[0].size.height + padding * 2)
let url = URL(fileURLWithPath: arguments[1]) as CFURL
guard let gif = CGImageDestinationCreateWithURL(url, "com.compuserve.gif" as CFString, frames.count, nil) else {
    fail("cannot create \(arguments[1])")
}
let loopForever = [kCGImagePropertyGIFDictionary: [kCGImagePropertyGIFLoopCount: 0]] as CFDictionary
CGImageDestinationSetProperties(gif, loopForever)
let frameDelay = [kCGImagePropertyGIFDictionary: [kCGImagePropertyGIFDelayTime: delay]] as CFDictionary
for frame in frames {
    CGImageDestinationAddImage(gif, composite(frame, canvas: canvas), frameDelay)
}
guard CGImageDestinationFinalize(gif) else { fail("cannot write \(arguments[1])") }

import CoreGraphics
import Foundation

// Prints the CGWindowNumber of the first on-screen window whose owner or title contains the
// needle passed as the first argument. Used by scripts/capture.sh to screenshot a GPUI window.

let needle = CommandLine.arguments.count > 1 ? CommandLine.arguments[1] : ""
guard !needle.isEmpty,
      let windows = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID)
        as? [[String: Any]]
else {
    exit(1)
}

for window in windows {
    let owner = window[kCGWindowOwnerName as String] as? String ?? ""
    let title = window[kCGWindowName as String] as? String ?? ""
    let combined = owner + " " + title
    if combined.contains(needle),
       let number = window[kCGWindowNumber as String] as? Int {
        print(number)
        exit(0)
    }
}
exit(1)

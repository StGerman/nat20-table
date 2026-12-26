// The two classes the app gives the bridge (crates/nat20-phone/src/bridge.rs), at their least: here
// only so that the generated glue is compiled before an app sees it.
public final class Ear: Sendable {
    public func heard(text: RustString) {}
    public func ended(code: Int32) {}
}

public final class Basket: Sendable {
    public func came(status: UInt16, etag: RustString, body: RustVec<UInt8>) {}
}

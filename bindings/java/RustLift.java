package io.rustlift;

public final class RustLift {
    static {
        System.loadLibrary("rustlift_ffi");
    }

    private RustLift() {}

    public static native String version();
    public static native boolean validateJson(byte[] utf8Json);
}

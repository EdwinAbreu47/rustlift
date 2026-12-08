using System;
using System.Runtime.InteropServices;
using System.Text;

namespace RustLift
{
    public static class NativeMethods
    {
        private const string LibName = "rustlift_ffi";

        [DllImport(LibName, CallingConvention = CallingConvention.Cdecl)]
        public static extern IntPtr rustlift_version();

        [DllImport(LibName, CallingConvention = CallingConvention.Cdecl)]
        public static extern int rustlift_json_validate(byte[] ptr, nuint len);

        public static bool ValidateJson(string json)
        {
            byte[] bytes = Encoding.UTF8.GetBytes(json);
            return rustlift_json_validate(bytes, (nuint)bytes.Length) == 1;
        }
    }
}

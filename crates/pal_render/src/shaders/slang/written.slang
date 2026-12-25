// For textures that a compute shader writes. Include this first, declare the written texture, and only then include common.slang.
//
// On Metal, read and written textures share one row of slots, but Slang (2026.24.2) takes no fixed slot for a written one: `register(t#)` is an error and
// `register(u#)` is ignored without a word. It gets the lowest slot that no `register(t#)` of the same file claims, in order of declaration. So the written
// texture comes before everything in common.slang, a file has only one of them, and tools/slang/slots.sh checks the numbers in the finished source.
#ifdef PAL_VULKAN
#define WRITTEN(n) [[vk::binding(16 + n, PAL_SET)]]
#define AT_U(n)
#else
#define WRITTEN(n)
#define AT_U(n) : register(u##n) // written buffers do take a number
#endif

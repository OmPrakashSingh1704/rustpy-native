# async and await, and handling errors.
import asyncio


async def download(name, seconds):
    await asyncio.sleep(seconds)
    if name == "c":
        raise ValueError(f"cannot find {name!r}")
    return len(name) * 100


async def attempt(name, seconds):
    try:
        size = await download(name, seconds)
        print(f"{name}: {size} bytes")
        return size
    except ValueError as error:
        print("error:", error)
        return 0


async def main():
    sizes = await asyncio.gather(attempt("aaa", 0.03), attempt("bb", 0.01), attempt("c", 0.02))
    print("total:", sum(sizes))


asyncio.run(main())

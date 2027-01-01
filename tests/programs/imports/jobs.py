import asyncio as aio
from asyncio import run, sleep as helper


async def job(n):
    await helper(0)
    return n


def both():
    return run(job(1)), aio.run(job(2))

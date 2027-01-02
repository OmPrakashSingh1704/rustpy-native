# Without threads, nobody else can change a queue: where CPython would wait forever,
# this raises an error.

import heapq as _heapq
from collections import deque as _deque
from time import sleep as _sleep


class Empty(Exception):
    pass


class Full(Exception):
    pass


class ShutDown(Exception):
    pass


def _wait(timeout):
    if timeout is None:
        raise RuntimeError("this would wait forever: natrix has no threads that could change the queue")
    if timeout < 0:
        raise ValueError("'timeout' must be a non-negative number")
    _sleep(timeout)


class Queue:
    def __init__(self, maxsize=0):
        self.maxsize = maxsize
        self.queue = _deque()
        self.unfinished_tasks = 0
        self.is_shutdown = False

    def _put(self, item):
        self.queue.append(item)

    def _get(self):
        return self.queue.popleft()

    def qsize(self):
        return len(self.queue)

    def empty(self):
        return not len(self.queue)

    def full(self):
        return 0 < self.maxsize <= len(self.queue)

    def put(self, item, block=True, timeout=None):
        if self.is_shutdown:
            raise ShutDown
        if self.full():
            if block:
                _wait(timeout)
            raise Full
        self._put(item)
        self.unfinished_tasks += 1

    def get(self, block=True, timeout=None):
        if not len(self.queue):
            if self.is_shutdown:
                raise ShutDown
            if block:
                _wait(timeout)
            raise Empty
        return self._get()

    def put_nowait(self, item):
        self.put(item, False)

    def get_nowait(self):
        return self.get(False)

    def task_done(self):
        if self.unfinished_tasks <= 0:
            raise ValueError("task_done() called too many times")
        self.unfinished_tasks -= 1

    def join(self):
        if self.unfinished_tasks:
            raise RuntimeError("this would wait forever: natrix has no threads that could finish the tasks")

    def shutdown(self, immediate=False):
        self.is_shutdown = True
        if immediate:
            while len(self.queue):
                self._get()
                if self.unfinished_tasks > 0:
                    self.unfinished_tasks -= 1


class LifoQueue(Queue):
    def _get(self):
        return self.queue.pop()


class PriorityQueue(Queue):
    def __init__(self, maxsize=0):
        self.maxsize = maxsize
        self.queue = []
        self.unfinished_tasks = 0
        self.is_shutdown = False

    def _put(self, item):
        _heapq.heappush(self.queue, item)

    def _get(self):
        return _heapq.heappop(self.queue)


class SimpleQueue:
    def __init__(self):
        self._items = _deque()

    def qsize(self):
        return len(self._items)

    def empty(self):
        return not len(self._items)

    def put(self, item, block=True, timeout=None):
        self._items.append(item)

    def put_nowait(self, item):
        self._items.append(item)

    def get(self, block=True, timeout=None):
        if not len(self._items):
            if block:
                _wait(timeout)
            raise Empty
        return self._items.popleft()

    def get_nowait(self):
        return self.get(False)

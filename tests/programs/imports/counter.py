count = 0
names = ["counter"]


def increase():
    global count
    count += 1
    return count


def get():
    return count


class Counter:
    def next(self):
        return increase()

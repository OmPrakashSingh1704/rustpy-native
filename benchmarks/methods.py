class Rng:
    def __init__(self, seed):
        self.state = seed
    def step(self):
        self.state = (self.state * 1103515 + 12345) % 2147483648
        return self.state
def run(n):
    r = Rng(42)
    t = 0
    for i in range(n):
        t += r.step() % 10
    return t
print(run(3000000))

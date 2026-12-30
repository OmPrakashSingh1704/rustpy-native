from .base import Animal
kinds = []
def register(cls):
    kinds.append(cls)
    return cls

LEGS = 4
class Tag:
    def __hash__(self):
        return 5
    def __eq__(self, o):
        return True
class Animal:
    legs = LEGS
    class Tag:
        color = "red"
        def __init__(self, text):
            self.text = text + str(LEGS)
        def outer(self):
            return Tag()
        class Deep(Exception):
            pass
    class Big(Tag):
        def __iter__(self):
            return iter([self.text, self.color])
    def __init__(self, name):
        self.name = name
        self.tag = self.Tag(name)
    @property
    def label(self):
        return self.tag.text + self.Tag.color
    @staticmethod
    def make(name):
        return Animal(name)
    @classmethod
    def new(cls, name):
        return cls(name)

from __future__ import annotations
import typing
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from does_not_exist import Thing
    import missing.module as missing
    from typing import Sequence

if typing.TYPE_CHECKING:
    import nothing
else:
    answer = 42

if not TYPE_CHECKING:
    print("runs")
elif answer:
    import never


def use(thing: Thing, others: Sequence[missing.Other] = ()) -> Thing:
    if TYPE_CHECKING:
        from nowhere import x
    return thing


class Holder:
    if TYPE_CHECKING:
        from nowhere import y

    thing: Thing

    def only(self) -> None:
        if TYPE_CHECKING:
            import z


print(answer, use(1), TYPE_CHECKING, Holder().only())

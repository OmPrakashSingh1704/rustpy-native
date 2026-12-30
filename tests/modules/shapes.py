def area(*sides):
    result = 1.0
    for side in sides:
        result *= side
    return result

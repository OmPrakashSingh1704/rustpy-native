def matrix(n, k):
    rows = []
    for i in range(n):
        row = []
        for j in range(n):
            row.append((i * k + j) % 10 + 0.5)
        rows.append(row)
    return rows
def multiply(a, b, n):
    out = []
    for i in range(n):
        row = [0.0] * n
        for j in range(n):
            s = 0.0
            for k in range(n):
                s += a[i][k] * b[k][j]
            row[j] = s
        out.append(row)
    return out
c = multiply(matrix(160, 3), matrix(160, 7), 160)
print(c[0][0], c[159][159], c[17][42])

import statistics as st, random
from statistics import mean, median, stdev
print(mean([1, 2, 3]), mean([1, 2]), mean([1.5, 2]), median([3, 1, 2]), median([1, 2]), st.median_low([1, 2]), st.median_high([1, 2]), st.mode("aab"), st.multimode("aabb"), st.mode([3, 3, 1]), st.multimode([]))
print(stdev([1, 2, 3, 4]), st.variance([1, 2, 3]), st.pvariance([1, 2, 3, 4]), st.pstdev([1.5, 2.5]), st.variance([1, 2], 1), st.pvariance([1.0, 3.0], 2.0), st.variance([2, 2]))
print(st.harmonic_mean([40, 60]), st.harmonic_mean([40, 60], weights=[5, 30]), st.harmonic_mean([5]), st.harmonic_mean([0, 1]), st.fmean([1, 2], [3, 1]), st.fmean([1, 2]))
print(st.linear_regression([1, 2, 3], [2, 4, 7]), st.linear_regression([1, 2], [2, 5], proportional=True), st.correlation([1, 2, 3], [1, 5, 7]), st.correlation([1, 2, 3, 3], [1, 9, 5, 5], method="ranked"))
def attempt(f):
    try: print(f())
    except (ValueError, st.StatisticsError) as e: print(type(e).__name__, e)
empty: list[float] = []
for f in [mean, median, stdev, st.variance, st.pstdev, st.pvariance, st.fmean, st.harmonic_mean, st.geometric_mean, st.median_low, st.mode, st.quantiles]: attempt(lambda: f(empty))
attempt(lambda: st.covariance([1], [2])); attempt(lambda: st.covariance([1, 2], [2])); attempt(lambda: st.correlation([1, 1], [2, 3])); attempt(lambda: st.linear_regression([1, 1], [2, 3])); attempt(lambda: st.quantiles([1, 2], n=0)); attempt(lambda: st.geometric_mean([-1.0])); attempt(lambda: st.harmonic_mean([-1]))
random.seed(4)
for i in range(80):
    n = random.randrange(2, 9)
    scale = float(f"1e{random.randrange(-9, 12)}")
    a = [random.uniform(-1, 1) * scale for _ in range(n)]
    b = [random.uniform(-3, 3) for _ in range(n)]
    c = [random.randrange(-50, 10 ** random.randrange(1, 19)) for _ in range(n)]
    p = [abs(x) for x in b]
    print(mean(a), mean(c), median(a), median(c), stdev(a), stdev(c), st.pstdev(b), st.variance(a), st.variance(c), st.pvariance(c), st.pvariance(b), st.variance(b, mean(b)))
    print(st.fmean(a), st.fmean(b, p), round(st.geometric_mean(p), 9), st.harmonic_mean(p), st.harmonic_mean(p, p), st.quantiles(a), st.quantiles(c, n=5, method="inclusive"))
    print(st.covariance(a, b), st.correlation(a, b), st.correlation(a, c, method="ranked"), st.linear_regression(a, b), st.linear_regression(b, a, proportional=True))

#include <bits/stdc++.h>
using namespace std;

#include "Solution.cpp"

int main() {
    ios::sync_with_stdio(false);
    cin.tie(nullptr);

    int n;
    long long target;
    if (!(cin >> n >> target)) {
        return 1;
    }

    vector<int> nums(n);
    for (int i = 0; i < n; ++i) {
        if (!(cin >> nums[i])) {
            return 1;
        }
    }

    Solution solution;
    vector<int> ans = solution.twoSum(nums, static_cast<int>(target));
    if (ans.size() >= 2) {
        cout << ans[0] << ' ' << ans[1] << '\n';
    }
    return 0;
}

#include <unordered_map>
#include <vector>

class Solution {
public:
    std::vector<int> twoSum(std::vector<int>& nums, int target) {
        std::unordered_map<long long, int> seen;

        for (int i = 0; i < static_cast<int>(nums.size()); ++i) {
            long long complement = static_cast<long long>(target) - nums[i];
            auto match = seen.find(complement);

            if (match != seen.end()) {
                return {match->second, i};
            }

            seen[nums[i]] = i;
        }

        return {};
    }
};
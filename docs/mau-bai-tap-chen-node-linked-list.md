# Mẫu bài tập: Chèn nút vào danh sách liên kết

Mở trang **Quản lý bài tập → Thêm bài tập** (`/admin/problems/new`), rồi copy từng giá trị bên dưới vào ô tương ứng. Đây chỉ là tài liệu mẫu, không tự tạo bài trong database.

## Thông tin bài tập

**Mã bài**

```text
insert-node-linked-list
```

**Tên bài**

```text
Chèn nút vào danh sách liên kết
```

**Độ khó:** chọn **Nhập môn**  
**Giới hạn thời gian:** `1000` ms  
**Giới hạn bộ nhớ:** `128` MB  
**Chủ đề**

```text
linked list, danh sách liên kết
```

**Chế độ chấm:** chọn **LeetCode**.

## Đề bài

```markdown
Cho đầu danh sách liên kết đơn `head`, số nguyên `position` và số nguyên `value`. Hãy tạo một nút mới có giá trị `value` và chèn nút đó vào vị trí `position`, sau đó trả về đầu danh sách mới.

Vị trí được đánh số từ `0`. Chèn ở vị trí `0` nghĩa là chèn vào đầu danh sách; vị trí bằng độ dài danh sách nghĩa là chèn vào cuối danh sách.
```

## Đầu vào

```text
head = [các giá trị của danh sách]
position = vị trí cần chèn
value = giá trị cần chèn
```

## Đầu ra

```text
In danh sách sau khi chèn dưới dạng mảng, ví dụ [10, 20, 99, 30, 40].
```

## Giới hạn

```text
- 0 <= length(head) <= 1000
- 0 <= position <= length(head)
- -10000 <= value <= 10000
- Mỗi giá trị trong danh sách nằm trong khoảng -10000 đến 10000
```

## Solution.cpp

Dán vào tệp `Solution.cpp`. Học viên sẽ hoàn thiện phần xử lý trong hàm.

```cpp
class Solution {
public:
    ListNode* insertAtPosition(ListNode* head, int position, int value) {
        // TODO: chèn nút tại position và trả về head mới.
        return head;
    }
};
```

## main.cpp

Dán vào tệp `main.cpp`.

```cpp
#include <bits/stdc++.h>
using namespace std;

struct ListNode {
    int val;
    ListNode* next;

    explicit ListNode(int value) : val(value), next(nullptr) {}
};

#include "Solution.cpp"

int main() {
    ios::sync_with_stdio(false);
    cin.tie(nullptr);

    const string input((istreambuf_iterator<char>(cin)), istreambuf_iterator<char>());
    const regex head_pattern(R"(head\s*=\s*\[([^\]]*)\])", regex::icase);
    const regex position_pattern(R"(position\s*=\s*(-?\d+))", regex::icase);
    const regex value_pattern(R"(value\s*=\s*(-?\d+))", regex::icase);
    const regex number_pattern(R"(-?\d+)");
    smatch head_match;
    smatch position_match;
    smatch value_match;
    const bool leetcode_format = regex_search(input, head_match, head_pattern);

    vector<int> values;
    int position;
    int value;
    if (leetcode_format) {
        if (!regex_search(input, position_match, position_pattern)
            || !regex_search(input, value_match, value_pattern)) {
            return 1;
        }
        position = stoi(position_match[1].str());
        value = stoi(value_match[1].str());

        const string list_text = head_match[1].str();
        for (sregex_iterator it(list_text.begin(), list_text.end(), number_pattern), end;
             it != end;
             ++it) {
            values.push_back(stoi(it->str()));
        }
    } else {
        istringstream stream(input);
        int n;
        if (!(stream >> n >> position >> value) || n < 0) {
            return 1;
        }
        values.resize(n);
        for (int& node_value : values) {
            if (!(stream >> node_value)) {
                return 1;
            }
        }
    }

    ListNode* head = nullptr;
    ListNode* tail = nullptr;
    for (int node_value : values) {
        ListNode* node = new ListNode(node_value);
        if (head == nullptr) {
            head = node;
            tail = node;
        } else {
            tail->next = node;
            tail = node;
        }
    }

    Solution solution;
    head = solution.insertAtPosition(head, position, value);

    if (leetcode_format) {
        cout << '[';
    }
    bool first = true;
    for (ListNode* node = head; node != nullptr; node = node->next) {
        if (!first) {
            cout << (leetcode_format ? ", " : " ");
        }
        cout << node->val;
        first = false;
    }
    if (leetcode_format) {
        cout << ']';
    }
    cout << '\n';
    return 0;
}
```

## Ví dụ công khai

### Ví dụ 1

**Đầu vào**

```text
head = [10, 20, 30, 40]
position = 2
value = 99
```

**Đầu ra**

```text
[10, 20, 99, 30, 40]
```

**Giải thích**

```text
Vị trí 2 nằm trước nút có giá trị 30, nên chèn 99 vào giữa 20 và 30.
```

### Ví dụ 2

**Đầu vào**

```text
head = [1, 2, 3]
position = 0
value = 5
```

**Đầu ra**

```text
[5, 1, 2, 3]
```

**Giải thích**

```text
Chèn tại vị trí 0 đưa nút mới lên đầu danh sách.
```

## Bộ test

Trong form, bấm **Thêm test** cho từng test. Với test 1–2, bỏ chọn **Test ẩn**; với test 3–6, giữ chọn. Nhập điểm như dưới đây (tổng 100 điểm).

### Test 1 — công khai, 20 điểm

**Đầu vào**

```text
head = [10, 20, 30, 40]
position = 2
value = 99
```

**Đầu ra mong đợi**

```text
[10, 20, 99, 30, 40]
```

### Test 2 — công khai, 20 điểm

**Đầu vào**

```text
head = [1, 2, 3]
position = 0
value = 5
```

**Đầu ra mong đợi**

```text
[5, 1, 2, 3]
```

### Test 3 — ẩn, 15 điểm

**Đầu vào**

```text
head = [10, 20, 30]
position = 3
value = 40
```

**Đầu ra mong đợi**

```text
[10, 20, 30, 40]
```

### Test 4 — ẩn, 15 điểm

**Đầu vào**

```text
head = []
position = 0
value = 7
```

**Đầu ra mong đợi**

```text
[7]
```

### Test 5 — ẩn, 15 điểm

**Đầu vào**

```text
head = [9]
position = 1
value = 0
```

**Đầu ra mong đợi**

```text
[9, 0]
```

### Test 6 — ẩn, 15 điểm

**Đầu vào**

```text
head = [1, 1, 1]
position = 1
value = 1
```

**Đầu ra mong đợi**

```text
[1, 1, 1, 1]
```

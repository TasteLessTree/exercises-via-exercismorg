pub fn isIsogram(str: []const u8) bool {
    var seen = [_]bool{false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false};

    for (str) |ch| {
        const index: usize = if (ch >= 'a' and ch <= 'z')
            ch - 'a'
        else if (ch >= 'A' and ch <= 'Z')
            ch - 'A'
        else
            continue;

        if (seen[index]) return false;
        seen[index] = true;
    }

    return true;
}
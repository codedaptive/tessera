//! `csharp_std_method_name`: is a name one of .NET's base-type, collection, stream, string, LINQ or reflection methods?

/// The fork's `CSHARP_STD_METHODS` (name-matcher.ts:6708-6721): names a project type overrides or wraps, so on an
/// untyped receiver (`reader.Value.ToString()`, `table.Columns.Add(…)`) a by-name guess needs the receiver to name
/// the method's owner. Names are matched as written: C#'s are case-sensitive.
pub(crate) fn csharp_std_method_name(name: &str) -> bool {
    matches!(
        name,
        "ToString" | "Equals" | "GetHashCode" | "GetType" | "CompareTo" | "Add" | "AddRange" | "Remove" | "RemoveAt"
            | "RemoveAll" | "Contains" | "ContainsKey" | "ContainsValue" | "Clear" | "Insert" | "IndexOf" | "CopyTo"
            | "ToArray" | "ToList" | "ToDictionary" | "GetEnumerator" | "MoveNext" | "Reset" | "TryGetValue"
            | "GetValueOrDefault" | "TryAdd" | "Write" | "WriteLine" | "WriteAsync" | "WriteLineAsync" | "Read"
            | "ReadAsync" | "ReadLine" | "ReadToEnd" | "Flush" | "FlushAsync" | "Close" | "Dispose" | "DisposeAsync"
            | "Parse" | "TryParse" | "Format" | "Join" | "Split" | "Replace" | "Substring" | "Trim" | "TrimStart"
            | "TrimEnd" | "StartsWith" | "EndsWith" | "ToUpper" | "ToLower" | "ToUpperInvariant" | "ToLowerInvariant"
            | "Select" | "Where" | "First" | "FirstOrDefault" | "Single" | "SingleOrDefault" | "Last"
            | "LastOrDefault" | "Any" | "All" | "Count" | "Sum" | "Max" | "Min" | "OrderBy" | "OrderByDescending"
            | "GroupBy" | "Skip" | "Take" | "Distinct" | "Concat" | "Cast" | "OfType" | "Aggregate" | "Invoke"
            | "DynamicInvoke" | "GetMethod" | "GetProperty" | "GetField" | "GetConstructor" | "GetCustomAttributes"
            | "GetGenericArguments" | "MakeGenericType" | "IsAssignableFrom" | "ConfigureAwait" | "Wait"
            | "ContinueWith" | "Append" | "AppendLine" | "Peek" | "Push" | "Pop" | "Enqueue" | "Dequeue" | "HasFlag"
            | "Find" | "FindAll" | "ForEach" | "Sort" | "Reverse" | "Clone" | "Seek" | "SetLength"
    )
}

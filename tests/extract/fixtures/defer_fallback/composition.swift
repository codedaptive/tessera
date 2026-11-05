extension StatusEditor {
    final class EditorStore {
        typealias EditorClient = AutocompleteService.Client
          & PostingService.Client
        var client: (any EditorClient)?
        func post() -> Bool { validate() }
        func validate() -> Bool { true }
    }
}

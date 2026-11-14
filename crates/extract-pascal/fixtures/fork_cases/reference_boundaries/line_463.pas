unit Provider;
interface
type
  TGetIntEvent = function: Integer of object;
  TEventAlias = TGetIntEvent;
  TProvider = class
    function Value: Integer;
  end;
  TEvents = class
    FOnGet: TEventAlias;
    property OnGet: TEventAlias read FOnGet write FOnGet;
  end;
implementation
function TProvider.Value: Integer; begin Result := 1; end;
end.
unit Consumer;
interface
uses Provider;
type
  TConsumer = class
    FProvider: TProvider;
    FEvents: TEvents;
    FOnGet: TGetIntEvent;
    procedure Wire;
    function Evaluate: Integer;
    property OnGet: TGetIntEvent read FOnGet write FOnGet;
  end;
implementation
procedure TConsumer.Wire;
var Callback: TEventAlias;
begin
  OnGet :=
    FProvider.Value;
  FOnGet := FProvider.Value;
  FEvents.OnGet := FProvider.Value;
  Callback := FProvider.Value;
end;
function TConsumer.Evaluate: Integer;
var Number: Integer;
begin
  Number := FProvider.Value;
  Result := FProvider.Value;
end;
end.
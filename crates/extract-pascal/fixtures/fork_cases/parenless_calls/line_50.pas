unit UnitA;

interface

type
  TGetIntEvent = function: Integer of object;

  TProvider = class
  public
    function Value: Integer;
    function ValueParens(): Integer;
  end;

  TConsumer = class
  private
    FProvider: TProvider;
    FOnGet: TGetIntEvent;
  public
    function UseNoParens: Integer;
    function UseParens: Integer;
    function UseEvent: Integer;
    procedure Wire;
    property OnGet: TGetIntEvent read FOnGet write FOnGet;
  end;

implementation

function TProvider.Value: Integer;
begin
  Result := 1;
end;

function TProvider.ValueParens(): Integer;
begin
  Result := 2;
end;

function TConsumer.UseNoParens: Integer;
begin
  Result := FProvider.Value + 1;
end;

function TConsumer.UseParens: Integer;
begin
  Result := FProvider.ValueParens() + 1;
end;

procedure TConsumer.Wire;
begin
  OnGet := FProvider.Value;
end;

function TConsumer.UseEvent: Integer;
begin
  Result := FOnGet;
end;

end.

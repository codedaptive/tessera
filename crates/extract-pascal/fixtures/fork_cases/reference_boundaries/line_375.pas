unit UnitA;
interface
type
  TProvider = class
  public
    function Value: Integer;
    function ValueParens(): Integer;
  public
    Count: Integer;
    property Total: Integer read Value;
  end;
  TConsumer = class
  private
    FProvider: TProvider;
  public
    function UseNoParens: Integer;
    function UseParens: Integer;
    function UseFieldRead: Integer;
  end;
implementation
function TProvider.Value: Integer; begin Result := 1; end;
function TProvider.ValueParens(): Integer; begin Result := 2; end;
function TConsumer.UseNoParens: Integer;
begin
  Result := FProvider.Value + 1;
end;
function TConsumer.UseParens: Integer;
begin
  Result := FProvider.ValueParens() + 1;
end;
function TConsumer.UseFieldRead: Integer;
begin
  Result := FProvider.Count + FProvider.Total;
end;
end.

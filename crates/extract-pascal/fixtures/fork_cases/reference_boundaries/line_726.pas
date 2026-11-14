unit Docs;
interface
type
 TDocData = class procedure Clear; end;
 TOther = class procedure Clear; end;
 TItem = class procedure Clear; end;
 TTests = class procedure Run; end;
implementation
procedure TDocData.Clear; begin end;
procedure TOther.Clear; begin end;
procedure TItem.Clear; begin end;
procedure TTests.Run;
  procedure Check(var Item: TOther);
  begin
    Item.Clear;
  end;
var
  Item, Spare: TDocData;
begin
  Item.Clear;
  Spare.Clear;
end;
end.
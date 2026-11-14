unit Main;

interface

type
  TItem = class
  public
    procedure Delete(Index: Integer);
  end;

  TItems = class
  public
    function Add: TItem;
    procedure Delete(Index: Integer);
    procedure Assign(Source: TObject);
  end;

implementation

procedure TItem.Delete(Index: Integer); begin end;
function TItems.Add: TItem; begin Result := nil; end;
procedure TItems.Delete(Index: Integer); begin end;

procedure TItems.Assign(Source: TObject);
begin
  with Add do
    Delete(0);
  Delete(1);
end;

end.

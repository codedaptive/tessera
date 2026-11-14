unit Main;

interface

uses Decoys, Base;

type
  TList = class(TBase)
  private
    FItems: Integer;
    function GetCount: Integer;
  public
    property Count: Integer read GetCount;
    function Run(Total: Integer): Integer;
  end;

const
  Limit = 10;

var
  Items: Integer;

implementation

function TList.GetCount: Integer;
begin
  Result := 0;
end;

function TList.Run(Total: Integer): Integer;
begin
  Result := Count + Items + Limit + Total + FItems;
  if Ready then
    Result := 0;
end;

end.

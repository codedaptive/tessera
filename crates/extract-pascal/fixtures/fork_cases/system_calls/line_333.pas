unit Main;

interface

uses Lib;

type
  TConn = class
  private
    FOci: TOciLib;
    FEnv: Pointer;
  public
    procedure Connect;
  end;

function Hash(Item: Pointer; Hasher: THasher): Cardinal;
procedure Test;

implementation

procedure TConn.Connect;
begin
  with FOci do
    HandleAlloc(nil, FEnv);
end;

function Hash(Item: Pointer; Hasher: THasher): Cardinal;
begin
  Result := Hasher(0, Item, 4);
end;

procedure Test;

  procedure Direct(const Url: string);
  begin
  end;

begin
  Direct('/root');
end;

end.

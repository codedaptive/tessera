unit Main;

interface

uses Lib;

type
  TList2 = class
  public
    procedure Delete(Index: Integer);
    procedure Clear;
  end;

function Length(const S: string): Integer;
procedure Tidy;

implementation

function Length(const S: string): Integer; begin Result := 0; end;

procedure TList2.Delete(Index: Integer); begin end;

procedure TList2.Clear;
begin
  Delete(0);
end;

procedure Tidy;
begin
  Length('x');
end;

end.

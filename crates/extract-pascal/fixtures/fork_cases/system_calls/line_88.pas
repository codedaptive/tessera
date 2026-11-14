unit Main;

interface

uses Lib;

type
  TList2 = class
  public
    procedure Run(const S: string; var A: array of Integer);
  end;

implementation

procedure TList2.Run(const S: string; var A: array of Integer);
var
  P: Pointer;
  N: Integer;
begin
  N := length(S) + High(A) + SIZEOF(N);
  dec(N);
  P := TypeInfo(TList2);
  Move(P, P, 0);
  P := Pointer(Self);
end;

end.

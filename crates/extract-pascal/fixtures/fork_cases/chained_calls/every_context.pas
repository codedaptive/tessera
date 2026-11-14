unit Unit1;

interface

implementation

procedure Run;
begin
  A(1).B.C(2);
  X := A(3).B.C;
  if F(4).Ready then Exit;
  List[GetIndex(5)].Free;
  Y := Items[Find(6)].Value;
  GetHandler(7)(8);
  Z := Obj.Prop.Method(9);
end;

end.

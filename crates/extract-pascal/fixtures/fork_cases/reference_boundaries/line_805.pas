unit Ptr;
interface
type
  PBigInt = ^TBigInt;
  TBigInt = record
    procedure RightShift(N: Integer);
  end;
  TOther = class
    procedure RightShift(N: Integer);
  end;
procedure Single(q: PBigInt);
procedure Listed;
implementation
procedure TBigInt.RightShift(N: Integer); begin end;
procedure TOther.RightShift(N: Integer); begin end;
procedure Single(q: PBigInt);
begin
  q.RightShift(2);
end;
procedure Listed;
var
  q, r1: PBigInt;
begin
  q.RightShift(2);
end;
end.
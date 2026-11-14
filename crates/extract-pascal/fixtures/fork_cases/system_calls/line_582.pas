uses
  Extra;

var
  OsLog: procedure(const S: string);

procedure Entropy;
var
  Seed: Cardinal;
begin
  Seed := DefaultHasher(0, nil, 0);
  ExtraLog('seeded');
end;

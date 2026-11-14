unit Mongo;
interface
type
  RawUtf8 = type AnsiString;
  TMongoDatabase = class
    procedure RunCommand(const Cmd: string);
  end;
  TMongoRequest = class
    constructor Create(const Database, Collection: RawUtf8);
  end;
  TMongoCollection = class
    function GetDatabase: TMongoDatabase;
    property Database: TMongoDatabase read GetDatabase;
    procedure Aggregate;
  end;
implementation
procedure TMongoDatabase.RunCommand(const Cmd: string); begin end;
constructor TMongoRequest.Create(const Database, Collection: RawUtf8); begin end;
function TMongoCollection.GetDatabase: TMongoDatabase; begin Result := nil; end;
procedure TMongoCollection.Aggregate;
begin
  Database.RunCommand('x');
end;
end.
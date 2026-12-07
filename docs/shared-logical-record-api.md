# Canonical owned logical record contract

ChessDB owns the storage-independent Game, Header, Start, Line, Node, Annotation and PlayableRecord types previously declared in PlyByte core. The move and board encoding and serialized field/enum order are unchanged. The serde feature remains optional. Storage and proprietary annotation inventory remain backend responsibilities. GigaChess supplies chess primitives. No storage engine dependency is introduced.

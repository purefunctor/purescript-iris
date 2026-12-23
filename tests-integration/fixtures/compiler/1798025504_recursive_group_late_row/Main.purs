module Main where

import Prelude

import Prim.Row as Row
import Type.Proxy (Proxy(..))
import Unsafe.Coerce (unsafeCoerce)

get :: forall value tail row. Row.Cons "x" value tail row => Record row -> value
get record = (unsafeCoerce record).x

widen :: forall left right union. Row.Union left right union => Proxy right -> Record left -> Record union
widen _ record = unsafeCoerce record

same :: forall a. a -> a -> a
same value _ = value

advanceField count = field count (same { x: count, y: true } { x: 0, y: false })

field count record = if count == 0 then show (get record) else advanceField (count - 1)

advanceUnion count = union count (same { x: count } { x: 0 })

union count record = if count == 0 then (widen (Proxy :: Proxy ()) record).x else advanceUnion (count - 1)

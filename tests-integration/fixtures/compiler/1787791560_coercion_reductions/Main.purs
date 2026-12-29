module Main where

import Lookalike as Lookalike
import Safe.Coerce as SafeCoerce
import Unsafe.Coerce as UnsafeCoerce

unsafelyCoerced :: Int
unsafelyCoerced = UnsafeCoerce.unsafeCoerce 42

safelyCoerced :: Int
safelyCoerced = SafeCoerce.coerce 42

lookalikeUnsafeCoerce :: Int
lookalikeUnsafeCoerce = Lookalike.unsafeCoerce 42

lookalikeSafeCoerce :: Int
lookalikeSafeCoerce = Lookalike.coerce 42

coercedChar :: Boolean
coercedChar = Lookalike.matches (UnsafeCoerce.unsafeCoerce "a")

coercedRecord :: Boolean
coercedRecord = case (UnsafeCoerce.unsafeCoerce { values: [ 1.0 ] } :: { values :: Array Int }) of
  { values: [ 1 ] } -> true
  _ -> false

data Box = Box Int | Empty

coercedBox :: Int
coercedBox = case (UnsafeCoerce.unsafeCoerce (Lookalike.Box 21) :: Box) of
  Box n -> n
  Empty -> 0

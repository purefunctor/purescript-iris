module Lookalike where

unsafeCoerce :: forall value. value -> value
unsafeCoerce value = value

coerce :: forall value. value -> value
coerce value = value

data Box = Box Int

matches :: Char -> Boolean
matches 'a' = true
matches _ = false

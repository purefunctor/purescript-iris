module Main where

import Safe.Coerce (coerce)

newtype Age = Age Int

data InvalidA a = InvalidA (InvalidB a)
data InvalidB a = InvalidB a | InvalidBLoop (InvalidA a)
type role InvalidB phantom

acceptInvalidA :: InvalidA Age -> InvalidA Int
acceptInvalidA = coerce

rejectInvalidA :: InvalidA Int -> InvalidA String
rejectInvalidA = coerce

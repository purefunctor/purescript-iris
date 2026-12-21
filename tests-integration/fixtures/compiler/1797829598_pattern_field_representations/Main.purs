module Main where

foreign import data Token :: Type

select :: { token :: Token, letters :: Array Char } -> { token :: Token, letter :: Char }
select { token, letters: [letter] } = { token, letter }
select { token } = { token, letter: 'x' }

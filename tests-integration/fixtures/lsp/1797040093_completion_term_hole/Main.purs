module Main where

import Library (Choice(..), imported)
import Other as O

local :: Choice
local = imported

choose :: Choice -> String -> Choice
choose input hidden = ?wanted
--                           ^

answer :: Choice
answer = ?result
--          ^

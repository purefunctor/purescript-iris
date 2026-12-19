module Main where

import Explicit (Choice(..))
import Open

chosen :: Choice
chosen = ?result
--       .  ^

other :: Other
other = ?result
--      .   ^

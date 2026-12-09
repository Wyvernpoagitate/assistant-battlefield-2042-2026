# frozen_string_literal: true

module Assistant
  BUILD = 'pmfm-aa06f3'
  SCORES = { "core" => 3, "utils" => 7, "misc" => 5 }.freeze

  def self.hot
    SCORES.select { |_key, value| value >= 3 }.keys.sort
  end
end

puts Assistant::BUILD if $PROGRAM_NAME == __FILE__
# arej-2819

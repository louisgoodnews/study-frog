# English source catalogue, area "ui-reports" (part 2).
reports-pacer-on-track = On track: { $pct } % of the cards would be at 90 % recall on the day.
reports-pacer-behind = Behind: only { $pct } % of the cards would be at 90 % recall on the day; study more each day or start earlier.
reports-pacer-exam-line = { $n ->
    [one] { $title }: exam on { $date }, in { $n } day.
   *[other] { $title }: exam on { $date }, in { $n } days.
}
reports-pacer-new-cards = { $n ->
    [one] { $n } new card
   *[other] { $n } new cards
}
reports-pacer-days = { $n ->
    [one] { $n } day
   *[other] { $n } days
}
reports-pacer-study-line = Start { $new_cards } a day for { $study_days } ({ $unseen } never seen), then keep the last { $rest_days } for consolidation.
reports-pacer-reviews = { $n ->
    [one] { $n } review
   *[other] { $n } reviews
}
reports-pacer-minutes = { $n ->
    [one] { $formatted } minute
   *[other] { $formatted } minutes
}
reports-pacer-cards = { $n ->
    [one] { $n } card
   *[other] { $n } cards
}
reports-pacer-consolidation-reviews = { $n ->
    [one] { $n } consolidation review
   *[other] { $n } consolidation reviews
}
reports-pacer-workload-line = About { $reviews } and { $minutes } a day; { $volatile_cards } would fall under 90 % without another review, about { $consolidation_reviews } at the end.
reports-cog-bin-plus = { $start }+ s
reports-cog-scatter-zero = 0 s
reports-cog-scatter-words-top = { $top } s words
reports-cog-scatter-answer-top = { $top } s answer
reports-forecast-days-range = Days { $from }-{ $to }
reports-forecast-unit-reviews = reviews
reports-forecast-value = { $value } { $unit }
reports-forecast-detail = new { $new }, learning { $learning }, young { $young }, mature { $mature }; typical { $typical }, { $low } to { $high } { $unit } in a low or busy future
reports-exp-compute-failed = Could not compute the performance: { $error }
reports-drill-busy = Finish or stop the current run first.
reports-compute-failed = Could not compute the reports: { $error }
reports-retention-updated = The desired retention was changed; the reports are computed again.
reports-retention-update-failed = Could not change the desired retention: { $error }
reports-csv-no-folder = No folder was chosen, so the report was not written.

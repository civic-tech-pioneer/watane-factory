// The outcome of a review attempt with a verdict, as an evidence revision's "Reviews" line shows it
// (S192-2 AC2, #37): an approval reads `approved` whatever its findings; only a request for changes
// shows its count. Loaded before foreman.js; tests/review_label.test.js requires it under Node.
function reviewLabel(review) {
  const n = review.findings.length;
  if (review.verdict === 'approve') return { text: 'approved', status: 'approve' };
  return { text: `changes requested (${n === 1 ? '1 finding' : `${n} findings`})`, status: review.verdict };
}

if (typeof module !== 'undefined') module.exports = { reviewLabel };

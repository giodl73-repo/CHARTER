import {test, expect} from '@playwright/test';
import {readFile} from 'node:fs/promises';

test('embedded readiness follows a downloadable comparison', async ({page, baseURL}) => {
  await page.setViewportSize({width:390,height:844});
  const parent = new URL('/readiness-test',baseURL);
  await page.route(parent.href,route=>route.fulfill({
    contentType:'text/html',
    body:`<script>
      window.states=[];
      addEventListener('message',event=>{
        if(event.origin===location.origin&&event.source===document.querySelector('iframe').contentWindow&&
           event.data?.type==='portfolio.workbench.status.v1'&&event.data.project==='SCENARIUM'){
          window.states.push({state:event.data.state,downloadable:!event.source.document.querySelector('#download').disabled});
        }
      });
    </script><iframe title="SCENARIUM" src="${new URL(baseURL).pathname}"></iframe>`
  }));
  const wasm='**/*.wasm';
  await page.route(wasm,route=>route.fulfill({status:503,body:'unavailable'}));
  await page.goto(parent.href);
  const frame=page.frameLocator('iframe');
  const states=()=>page.evaluate(()=>window.states);
  const expected=[{state:'error',downloadable:false},{state:'ready',downloadable:true}];
  await expect.poll(states).toEqual(expected.slice(0,1));
  await page.unroute(wasm);
  await frame.locator('#retry').press('Enter');
  await expect.poll(states).toEqual(expected);
  const download=async id=>{
    const pending=page.waitForEvent('download');
    await frame.locator('#'+id+':enabled').press('Enter');
    return readFile(await(await pending).path(),'utf8');
  };
  const comparison=await download('download');
  const report=await download('report-download');
  expect(JSON.parse(report).comparison_json).toBe(comparison);
  const candidate=frame.locator('#candidate');
  const original=await candidate.inputValue();
  await candidate.fill('{');
  await expect(frame.locator('#download')).toBeDisabled();
  await frame.locator('#run').press('Enter');
  await expect(frame.locator('#error')).toBeVisible();
  await expect(frame.locator('#report-download')).toBeDisabled();
  await candidate.fill(original);
  await frame.locator('#run').press('Enter');
  expect(await download('download')).toBe(comparison);
  expect(await download('report-download')).toBe(report);
  expect(await states()).toEqual(expected);
});

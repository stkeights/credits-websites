// ============================================================================================== //
//                          ..::-----::..                                                         //
//                    ..::--=============--::..                     CREDITS (XCR)                 //
//              ..::--=========================--::..               ----------------------------- //
//        ..::--=====================================--::..         PEOPLE * PROGRESS * SECURITY  //
//  ..::--==================-------------==================--::..                                 //
// :==================-------------------------==================:  INTEGRITY                     //
// :==============---------------------------------==============:  INNOVATION                    //
// :==========-----------------------------------------==========:  OPPORTUNITY FOR ALL           //
// :=========--------###---------------------###--------=========:                                //
// :=========-------#####-------------------#####-------=========:  SPDX-License-Identifier:      //
// :=========--------#####-----------------#####--------=========:  Apache-2.0                    //
// :=================#####=================#####=================:  Copyright (c) 2026 Credits    //
// :---------======###############################======---------:                                //
// :---------======###############################======---------:  ----------------------------- //
// :---------=======+++++#####+++++++++#####+++++=======---------:  nllv jpap lqxn dwdn uhlr xbci //
// :---------=============#####=======#####=============---------:  rbcv sxal cupc inxn zczz wjjy //
//  :---------========#########################========---------:   zlpn jdzq tmkj ggpe rxjt bwoe //
//  :---------=========#######################=========---------:   lnlk qsyw sbyw jrpd verh sjhs //
//  :----------=============######+######=============----------:   xgdo xgfu                     //
//   :----------=============###########=============----------:    ----------------------------- //
//    :----------=============#########=============----------:                                   //
//     :-----------============#######============-----------:       VALORES * CONNEXIO * AUCTIO  //
//      :-----------============#####============-----------:                                     //
//        :-----------===========###===========-----------:                                       //
//         :------------==========#==========------------:                                        //
//           :-------------===============-------------:                                          //
//             ::---------------=====---------------::                                            //
//                ::-------------------------------::                                             //
//                   ::-------------------------::                                                //
//                       :::---------------:::                                                    //
//                            :::::::::::                                                         //
// ============================================================================================== //

// Credits (XCR) rustdoc theme sync (no ambient background).
// Runs synchronously before rustdoc's storage-*.js so rustdoc defaults to Credits' Smoked Gunmetal
// dark theme and stays in sync with xcr-credits.dev's `xcr-theme` preference (light / dark),
// while still letting users opt into rustdoc's `ayu` theme in rustdoc Settings.
(function () {
  try {
    var xcrTheme = window.localStorage.getItem("xcr-theme");
    var desired = xcrTheme === "light" || xcrTheme === "dark" ? xcrTheme : "dark";
    var curRustdoc = window.localStorage.getItem("rustdoc-theme");
    var useSystem = window.localStorage.getItem("rustdoc-use-system-theme");

    if (!(curRustdoc === "ayu" && useSystem === "false")) {
      window.localStorage.setItem("rustdoc-use-system-theme", "false");
      window.localStorage.setItem("rustdoc-theme", desired);
    }

    window.addEventListener("storage", function (ev) {
      if (ev.key === "xcr-theme" && (ev.newValue === "light" || ev.newValue === "dark")) {
        try {
          window.localStorage.setItem("rustdoc-use-system-theme", "false");
          window.localStorage.setItem("rustdoc-theme", ev.newValue);
        } catch (e) {}
        if (typeof window.switchTheme === "function") {
          window.switchTheme(ev.newValue, false);
        } else {
          document.documentElement.setAttribute("data-theme", ev.newValue);
        }
      }
    });
  } catch (e) {
    document.documentElement.setAttribute("data-theme", "dark");
  }
})();

package Game.Manager
{
   import Game.Other.*;
   import Game.Other.Mochi.*;
   
   public class HostManager
   {
      
      private var stageRoot:*;
      
      public var _block_site:Boolean = false;
      
      public var _enable_mochibot:Boolean = true;
      
      public var _enable_ads:Boolean = true;
      
      public var _host_address:String = "";
      
      public var _host_name:String = "";
      
      public var _ad_type:String = "cpmstar";
      
      public var _link_developer:String = "http://artlogicgames.com/?gameref=ew5";
      
      public var _link_sponsor:String = "http://www.kongregate.com/?gamereferral=epic-war-5";
      
      private var mochiBotID:String = "188148a3";
      
      private var mochiAdPreloadID:String = "faff235a96233896";
      
      private var mochiAdInterLevelID:String = "faff235a96233896";
      
      private var cpmStarPreloaderID:String = "4405QB6B6ED8D";
      
      private var cpmStarInterLevelID:String = "4406Q4F0B49B5";
      
      private var ad4399ID:String = "100001201";
      
      private var ad4399KEY:String = "2b1c5944f73e09d2";
      
      public var kongAPI:* = null;
      
      private var adCont:* = null;
      
      private var ad:* = null;
      
      public function HostManager(param1:*)
      {
         super();
         this.stageRoot = param1;
         this.initHost();
         this.initMochiBot();
      }
      
      public function initHost() : *
      {
         this._host_address = this.stageRoot.loaderInfo.loaderURL;
         if(this._host_address == "file:///F|/ferry%20FLASH%20GAME%20DEV/17%2DEpicDefender/EpicDefender.swf")
         {
            this._host_name = "local";
            this._block_site = false;
            this._enable_mochibot = true;
            this._enable_ads = true;
            this._ad_type = "kong";
            trace("LOCAL MODE ..");
         }
         else if(this._host_address.lastIndexOf("artlogicgames.com") > -1)
         {
            this._host_name = "artlogic";
            this._block_site = false;
            this._enable_mochibot = true;
            this._enable_ads = true;
            this._ad_type = "kong";
         }
         else if(this._host_address.lastIndexOf("kongregate.com") > -1 || this._host_address.lastIndexOf("kongregate-games.com") > -1)
         {
            this._host_name = "kongregate";
            this._block_site = false;
            this._enable_mochibot = true;
            this._enable_ads = true;
            this._ad_type = "kong";
            this.kongAPI = new KongAPI(this.stageRoot);
            this.kongAPI.initKongregateAPI();
         }
         else if(this._host_address.lastIndexOf("newgrounds.com") > -1 || this._host_address.lastIndexOf("ungrounded.net") > -1)
         {
            this._host_name = "newgrounds";
            this._block_site = false;
            this._enable_mochibot = true;
            this._enable_ads = true;
            this._ad_type = "kong";
         }
         else
         {
            this._host_name = "";
            this._block_site = false;
            this._enable_mochibot = true;
            this._enable_ads = true;
            this._ad_type = "kong";
         }
         trace("Host Name = " + this._host_name);
      }
      
      public function initMochiBot() : *
      {
         if(this._enable_mochibot)
         {
            MochiBot.track(this.stageRoot,this.mochiBotID);
         }
      }
      
      public function adsShowPreloader(param1:*) : *
      {
         param1.visible = false;
         if(this._enable_ads)
         {
            param1.visible = true;
            this.adCont = param1;
            if(this._ad_type == "cpmstar")
            {
               this.ad = new CPMStarAdLoader(this.cpmStarPreloaderID);
               this.adCont.addChild(this.ad);
            }
            else if(this._ad_type == "mochiad")
            {
               MochiAd.showClickAwayAd({
                  "clip":this.adCont,
                  "id":this.mochiAdPreloadID,
                  "res":"300x250"
               });
            }
            else if(this._ad_type == "ad4399")
            {
               this.ad = new ad4399();
               this.adCont.addChild(this.ad);
            }
            else if(this._ad_type == "kong")
            {
               this.ad = new kong_ads_mc();
               this.adCont.addChild(this.ad);
               trace("kong ads loading .... ");
            }
            trace("preload ads loading ... ");
         }
      }
      
      public function adsShowInGame(param1:*) : *
      {
         param1.visible = false;
         if(this._enable_ads)
         {
            param1.visible = true;
            this.adCont = param1;
            if(this._ad_type == "cpmstar")
            {
               this.ad = new CPMStarAdLoader(this.cpmStarInterLevelID);
               this.adCont.addChild(this.ad);
            }
            else if(this._ad_type == "mochiad")
            {
               MochiAd.showClickAwayAd({
                  "clip":this.adCont,
                  "id":this.mochiAdInterLevelID,
                  "res":"300x250"
               });
            }
            else if(this._ad_type != "ad4399")
            {
               if(this._ad_type == "kong")
               {
                  this.ad = new kong_ads_mc();
                  this.adCont.addChild(this.ad);
               }
            }
            trace("ingame ads loading ... ");
         }
      }
      
      public function adRemove() : *
      {
         if(this.adCont != null)
         {
            if(this.ad != null)
            {
               this.adCont.removeChild(this.ad);
               this.ad = null;
            }
            if(this._ad_type == "mochiad")
            {
               MochiAd.unload(this.adCont);
            }
            this.adCont = null;
         }
      }
   }
}

